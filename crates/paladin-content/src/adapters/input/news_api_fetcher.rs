use crate::adapters::input::http_content_fetcher::HttpContentFetcher;
use crate::services::content_fetching_service::ContentFetchingService;
use crate::services::content_list_fetching_service::ContentListFetchingService;
use paladin_core::platform::container::content::{ContentItem, ContentType, TextContent};
use paladin_core::platform::container::content_list::ContentList;
use reqwest::header::HeaderValue;
use serde::Deserialize;
use std::fmt;
use std::time::Duration;
use url::Url;
use urlencoding;

/// Fetches a News API article list for a query.
///
/// Credential handling (HYG-01):
/// - the key travels only in a sensitive `X-Api-Key` header, never in the URL;
/// - the client follows no redirect, because reqwest strips only `Authorization`, `Cookie`,
///   `Cookie2`, `Proxy-Authorization` and `WWW-Authenticate` on a cross-host redirect and would
///   forward a custom header to the redirect target;
/// - no error text carries the key or the request URL, and `Debug` prints `<redacted>`.
#[doc(hidden)]
#[derive(Clone)]
pub struct NewsApiFetcher {
    api_key: String,
    base_url: String,
    /// The no-redirect client, or the (key-free) reason it could not be built. Keeping the
    /// failure as data lets `new` stay infallible and panic-free; each fetch reports it.
    http_client: Result<reqwest::blocking::Client, String>,
    content_fetcher: Option<HttpContentFetcher>,
}

impl fmt::Debug for NewsApiFetcher {
    /// Manual `Debug`: the API key is never rendered.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NewsApiFetcher")
            .field("api_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("content_fetcher", &self.content_fetcher)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Deserialize)]
struct NewsApiResponse {
    status: String,
    #[serde(rename = "totalResults")]
    #[allow(dead_code)]
    total_results: u32,
    articles: Vec<NewsArticle>,
}

#[derive(Debug, Deserialize, Clone)]
struct NewsArticle {
    source: NewsSource,
    author: Option<String>,
    title: String,
    description: Option<String>,
    url: String,
    #[serde(rename = "urlToImage")]
    #[allow(dead_code)]
    url_to_image: Option<String>,
    #[serde(rename = "publishedAt")]
    #[allow(dead_code)]
    published_at: String,
    content: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
struct NewsSource {
    #[allow(dead_code)]
    id: Option<String>,
    name: String,
}

const NEWS_API_BASE_URL: &str = "https://newsapi.org";

/// A server-supplied `status` is embedded in an error only when it is ASCII alphanumeric and at
/// most 32 bytes. The check covers the whole value before any decision, so nothing is sliced.
fn is_safe_status(status: &str) -> bool {
    !status.is_empty() && status.len() <= 32 && status.bytes().all(|b| b.is_ascii_alphanumeric())
}

impl NewsApiFetcher {
    #[cfg(test)]
    fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }

    /// Build the one HTTP client every fetch uses: 10 s timeout and `redirect::Policy::none()`.
    fn build_client() -> Result<reqwest::blocking::Client, String> {
        reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| format!("Failed to create News API HTTP client: {}", e.without_url()))
    }

    /// Create a fetcher for the given News API key.
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            base_url: NEWS_API_BASE_URL.to_string(),
            http_client: Self::build_client(),
            content_fetcher: None,
        }
    }

    /// Build a GET request to `url` carrying the key in a sensitive `X-Api-Key` header.
    ///
    /// Refuses, before any request exists, an empty key, a key that is not a valid HTTP header
    /// value, and a client that failed to build. No returned message contains the key or a URL.
    fn authenticated_request(
        &self,
        url: &str,
    ) -> Result<reqwest::blocking::RequestBuilder, String> {
        let client = self.http_client.as_ref().map_err(Clone::clone)?;
        if self.api_key.is_empty() {
            return Err("News API key is empty".to_string());
        }
        let mut key = HeaderValue::from_str(&self.api_key)
            .map_err(|_| "News API key is not a valid HTTP header value".to_string())?;
        key.set_sensitive(true);
        Ok(client
            .get(url)
            .header("X-Api-Key", key)
            .header("User-Agent", "paladin-content-fetcher/1.0"))
    }

    pub fn with_content_fetcher(mut self, fetcher: HttpContentFetcher) -> Self {
        self.content_fetcher = Some(fetcher);
        self
    }

    fn build_news_api_url(&self, query: &str, page_size: u32, page: u32) -> String {
        format!(
            "{}/v2/everything?q={}&pageSize={}&page={}",
            self.base_url,
            urlencoding::encode(query),
            page_size,
            page
        )
    }

    fn create_content_item_from_article(
        &self,
        article: &NewsArticle,
    ) -> Result<ContentItem, String> {
        // Create basic text content with article metadata
        let text_content = TextContent::new(None, article.content.clone())
            .map_err(|e| format!("Failed to create text content: {}", e))?;

        let content_type = ContentType::Text(text_content);
        let mut content_item = ContentItem::new(content_type)
            .map_err(|e| format!("Failed to create content item: {}", e))?;

        // Set article metadata using setter methods
        let article_url =
            Url::parse(&article.url).map_err(|e| format!("Invalid article URL: {}", e))?;

        content_item.set_url(Some(article_url.clone()));
        content_item.set_source_url(Some(article_url));
        content_item.set_title(Some(article.title.clone()));
        content_item.set_description(article.description.clone());
        content_item.set_author(article.author.clone());
        content_item.set_source(Some(article.source.name.clone()));

        // Note: source_id and pub_date are not available in the current ContentItem API
        // These would need to be added to the ContentItem if needed

        // Add news-related tags
        let mut tags = vec!["news".to_string(), article.source.name.clone()];
        if let Some(author) = &article.author {
            tags.push(format!("author:{}", author));
        }
        content_item.set_tags(Some(tags));

        Ok(content_item)
    }

    fn fetch_article_content(&self, article: &NewsArticle) -> Result<ContentItem, String> {
        if let Some(ref content_fetcher) = self.content_fetcher {
            // Use HTTP content fetcher to get full article content
            let mut content_item = content_fetcher.fetch_content(&article.url)?;

            // Override with news API metadata which might be more accurate
            content_item.set_title(Some(article.title.clone()));
            content_item.set_description(article.description.clone());
            content_item.set_author(article.author.clone());
            content_item.set_source(Some(article.source.name.clone()));

            // Add news-specific tags
            let mut existing_tags = content_item.tags().cloned().unwrap_or_default();
            existing_tags.extend(vec!["news".to_string(), article.source.name.clone()]);
            if let Some(author) = &article.author {
                existing_tags.push(format!("author:{}", author));
            }
            content_item.set_tags(Some(existing_tags));

            Ok(content_item)
        } else {
            // Fall back to creating content item from article metadata only
            self.create_content_item_from_article(article)
        }
    }
}

impl ContentListFetchingService for NewsApiFetcher {
    fn fetch_content_list(&self, query: &str) -> Result<ContentList, String> {
        let url = self.build_news_api_url(query, 20, 1);

        let response = self
            .authenticated_request(&url)?
            .send()
            // `without_url` strips the request URL, so the error never carries host or query.
            .map_err(|e| format!("Failed to fetch from News API: {}", e.without_url()))?;

        let http_status = response.status();
        if http_status.is_redirection() {
            // Never followed: the header-bearing client must not reach another host.
            return Err(format!(
                "News API responded with a redirect (HTTP {}); redirects are not followed",
                http_status.as_u16()
            ));
        }
        if !http_status.is_success() {
            return Err(format!("News API error: HTTP {}", http_status));
        }

        let news_response: NewsApiResponse = response
            .json()
            .map_err(|e| format!("Failed to parse News API response: {}", e.without_url()))?;

        if news_response.status != "ok" {
            // The status is server-controlled text: embed it only when it has a safe shape.
            return Err(if is_safe_status(&news_response.status) {
                format!("News API returned error status: {}", news_response.status)
            } else {
                "News API returned an unexpected status".to_string()
            });
        }

        // Create content list
        let mut content_list = ContentList::new();

        // Set metadata
        let list_name = format!("News: {}", query);
        let list_url = Url::parse(&format!("newsapi://query/{}", urlencoding::encode(query)))
            .map_err(|e| format!("Failed to create list URL: {}", e))?;

        content_list.set_name(Some(list_name));
        content_list.set_url(Some(list_url));
        content_list.set_source(Some("news_api".to_string()));

        // Add content items
        for article in &news_response.articles {
            match self.fetch_article_content(article) {
                Ok(content_item) => {
                    content_list.add_item(content_item);
                }
                Err(e) => {
                    eprintln!(
                        "Failed to fetch content for article '{}': {}",
                        article.title, e
                    );
                    // For failed items, we could create a placeholder content item
                    // or implement a retry mechanism later
                    if let Ok(placeholder_item) = self.create_content_item_from_article(article) {
                        content_list.add_item(placeholder_item);
                    }
                }
            }
        }

        Ok(content_list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockito::Server;

    fn create_mock_news_response() -> serde_json::Value {
        serde_json::json!({
            "status": "ok",
            "totalResults": 2,
            "articles": [
                {
                    "source": {
                        "id": "test-news",
                        "name": "Test News"
                    },
                    "author": "John Doe",
                    "title": "Test Article 1",
                    "description": "This is a test article",
                    "url": "https://example.com/article1",
                    "urlToImage": "https://example.com/image1.jpg",
                    "publishedAt": "2023-01-01T12:00:00Z",
                    "content": "This is the content of the test article..."
                },
                {
                    "source": {
                        "id": "tech-news",
                        "name": "Tech News"
                    },
                    "author": "Jane Smith",
                    "title": "Test Article 2",
                    "description": "Another test article",
                    "url": "https://example.com/article2",
                    "urlToImage": null,
                    "publishedAt": "2023-01-02T10:30:00Z",
                    "content": "Content of the second test article..."
                }
            ]
        })
    }

    #[test]
    fn test_fetch_content_list_success() {
        let mut server = Server::new();

        // Mock the News API response
        let mock_response = create_mock_news_response();
        let _mock = server
            .mock("GET", mockito::Matcher::Any)
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(mock_response.to_string())
            .create();

        // Create fetcher with mock server URL as base (in real implementation, you'd inject the base URL)
        let _fetcher = NewsApiFetcher::new("test-api-key".to_string());

        // Note: This test would need the fetcher to accept a base URL for the API
        // For now, we'll test the parsing logic separately
    }

    #[test]
    fn test_create_content_item_from_article() {
        let article = NewsArticle {
            source: NewsSource {
                id: Some("test-id".to_string()),
                name: "Test Source".to_string(),
            },
            author: Some("Test Author".to_string()),
            title: "Test Title".to_string(),
            description: Some("Test Description".to_string()),
            url: "https://example.com/test".to_string(),
            url_to_image: None,
            published_at: "2023-01-01T12:00:00Z".to_string(),
            content: Some("Test content".to_string()),
        };

        let fetcher = NewsApiFetcher::new("test-key".to_string());
        let result = fetcher.create_content_item_from_article(&article);

        assert!(result.is_ok());
        let content_item = result.unwrap();

        assert_eq!(content_item.title(), Some(&"Test Title".to_string()));
        assert_eq!(
            content_item.description(),
            Some(&"Test Description".to_string())
        );
        assert_eq!(content_item.author(), Some(&"Test Author".to_string()));
        assert_eq!(content_item.source(), Some(&"Test Source".to_string()));
        assert!(content_item.tags().unwrap().contains(&"news".to_string()));
    }

    #[test]
    fn test_build_news_api_url() {
        let fetcher = NewsApiFetcher::new("test-key".to_string());
        let url = fetcher.build_news_api_url("rust programming", 10, 1);

        assert!(url.contains("q=rust%20programming"));
        assert!(url.contains("pageSize=10"));
        assert!(url.contains("page=1"));
        // HYG-01: the key travels in the `X-Api-Key` header, never in the URL.
        assert!(!url.contains("test-key"));
        assert!(!url.to_lowercase().contains("apikey"));
    }

    #[test]
    fn test_with_content_fetcher() {
        let http_fetcher = HttpContentFetcher::new();
        let fetcher =
            NewsApiFetcher::new("test-key".to_string()).with_content_fetcher(http_fetcher);

        assert!(fetcher.content_fetcher.is_some());
    }

    #[test]
    fn test_parse_news_api_response() {
        let json_response = create_mock_news_response();
        let news_response: Result<NewsApiResponse, _> = serde_json::from_value(json_response);

        assert!(news_response.is_ok());
        let response = news_response.unwrap();
        assert_eq!(response.status, "ok");
        assert_eq!(response.total_results, 2);
        assert_eq!(response.articles.len(), 2);
        assert_eq!(response.articles[0].title, "Test Article 1");
        assert_eq!(response.articles[1].source.name, "Tech News");
    }

    #[test]
    fn test_fetcher_creation() {
        let fetcher = NewsApiFetcher::new("my-api-key".to_string());
        assert_eq!(fetcher.api_key, "my-api-key");
        assert!(fetcher.content_fetcher.is_none());
    }

    #[test]
    fn test_build_url_with_special_characters() {
        let fetcher = NewsApiFetcher::new("key".to_string());
        let url = fetcher.build_news_api_url("rust & python", 20, 2);

        // Verify URL encoding
        assert!(url.contains("rust%20%26%20python"));
        assert!(url.contains("pageSize=20"));
        assert!(url.contains("page=2"));
    }

    #[test]
    fn test_build_url_pagination() {
        let fetcher = NewsApiFetcher::new("key".to_string());

        let url1 = fetcher.build_news_api_url("test", 50, 1);
        let url2 = fetcher.build_news_api_url("test", 50, 5);

        assert!(url1.contains("page=1"));
        assert!(url2.contains("page=5"));
        assert!(url1.contains("pageSize=50"));
        assert!(url2.contains("pageSize=50"));
    }

    #[test]
    fn test_article_without_optional_fields() {
        let article = NewsArticle {
            source: NewsSource {
                id: None,
                name: "Source".to_string(),
            },
            author: None,
            title: "Title".to_string(),
            description: None,
            url: "https://example.com".to_string(),
            url_to_image: None,
            published_at: "2023-01-01T00:00:00Z".to_string(),
            content: None,
        };

        let fetcher = NewsApiFetcher::new("key".to_string());
        let result = fetcher.create_content_item_from_article(&article);

        assert!(result.is_ok());
        let content_item = result.unwrap();

        assert_eq!(content_item.title(), Some(&"Title".to_string()));
        assert_eq!(content_item.description(), None);
        assert_eq!(content_item.author(), None);
        assert!(content_item.tags().unwrap().contains(&"news".to_string()));
    }

    #[test]
    fn test_article_with_all_fields() {
        let article = NewsArticle {
            source: NewsSource {
                id: Some("src-123".to_string()),
                name: "Full Source".to_string(),
            },
            author: Some("Full Author".to_string()),
            title: "Full Title".to_string(),
            description: Some("Full Description".to_string()),
            url: "https://example.com/full".to_string(),
            url_to_image: Some("https://example.com/image.jpg".to_string()),
            published_at: "2023-12-25T18:30:00Z".to_string(),
            content: Some("Full content text here".to_string()),
        };

        let fetcher = NewsApiFetcher::new("key".to_string());
        let result = fetcher.create_content_item_from_article(&article);

        assert!(result.is_ok());
        let content_item = result.unwrap();

        assert_eq!(content_item.title(), Some(&"Full Title".to_string()));
        assert_eq!(
            content_item.description(),
            Some(&"Full Description".to_string())
        );
        assert_eq!(content_item.author(), Some(&"Full Author".to_string()));
        assert_eq!(content_item.source(), Some(&"Full Source".to_string()));

        let tags = content_item.tags().unwrap();
        assert!(tags.contains(&"news".to_string()));
        assert!(tags.contains(&"Full Source".to_string()));
        assert!(tags.contains(&"author:Full Author".to_string()));
    }

    #[test]
    fn test_article_with_invalid_url() {
        let article = NewsArticle {
            source: NewsSource {
                id: None,
                name: "Source".to_string(),
            },
            author: None,
            title: "Title".to_string(),
            description: None,
            url: "not-a-valid-url".to_string(),
            url_to_image: None,
            published_at: "2023-01-01T00:00:00Z".to_string(),
            content: Some("content".to_string()),
        };

        let fetcher = NewsApiFetcher::new("key".to_string());
        let result = fetcher.create_content_item_from_article(&article);

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(error.contains("Invalid article URL"));
    }

    #[test]
    fn test_news_source_structure() {
        let source = NewsSource {
            id: Some("test-id".to_string()),
            name: "Test Name".to_string(),
        };

        assert_eq!(source.id, Some("test-id".to_string()));
        assert_eq!(source.name, "Test Name");
    }

    #[test]
    fn test_news_source_without_id() {
        let source = NewsSource {
            id: None,
            name: "Name Only".to_string(),
        };

        assert_eq!(source.id, None);
        assert_eq!(source.name, "Name Only");
    }

    #[test]
    fn test_news_article_clone() {
        let article = NewsArticle {
            source: NewsSource {
                id: Some("id".to_string()),
                name: "Name".to_string(),
            },
            author: Some("Author".to_string()),
            title: "Title".to_string(),
            description: Some("Desc".to_string()),
            url: "https://example.com".to_string(),
            url_to_image: Some("https://example.com/img.jpg".to_string()),
            published_at: "2023-01-01T00:00:00Z".to_string(),
            content: Some("Content".to_string()),
        };

        let cloned = article.clone();
        assert_eq!(article.title, cloned.title);
        assert_eq!(article.author, cloned.author);
        assert_eq!(article.source.name, cloned.source.name);
    }

    #[test]
    fn test_api_response_deserialization() {
        let json = r#"{
            "status": "ok",
            "totalResults": 1,
            "articles": [
                {
                    "source": {
                        "id": "bbc-news",
                        "name": "BBC News"
                    },
                    "author": "BBC Reporter",
                    "title": "Breaking News",
                    "description": "Latest update",
                    "url": "https://bbc.com/news/123",
                    "urlToImage": "https://bbc.com/img.jpg",
                    "publishedAt": "2023-06-15T14:20:00Z",
                    "content": "Full article content..."
                }
            ]
        }"#;

        let response: Result<NewsApiResponse, _> = serde_json::from_str(json);
        assert!(response.is_ok());

        let parsed = response.unwrap();
        assert_eq!(parsed.status, "ok");
        assert_eq!(parsed.total_results, 1);
        assert_eq!(parsed.articles.len(), 1);
        assert_eq!(parsed.articles[0].source.id, Some("bbc-news".to_string()));
    }

    #[test]
    fn test_fetcher_debug_format() {
        let fetcher = NewsApiFetcher::new("secret-key".to_string());
        let debug_str = format!("{:?}", fetcher);

        assert!(debug_str.contains("NewsApiFetcher"));
        assert!(debug_str.contains("<redacted>"));
        assert!(!debug_str.contains("secret-key"));
    }

    // ---- HYG-01 behaviour tests -------------------------------------------------------------

    use mockito::Matcher;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const KEY: &str = "test-key";

    fn fetcher_for(server: &Server) -> NewsApiFetcher {
        NewsApiFetcher::new(KEY.to_string()).with_base_url(server.url())
    }

    #[test]
    fn key_travels_in_x_api_key_header_and_not_in_the_query() {
        let mut server = Server::new();
        let mock = server
            .mock("GET", "/v2/everything")
            .match_query(Matcher::Regex(r"^q=rust&pageSize=20&page=1$".to_string()))
            .match_header("x-api-key", KEY)
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(create_mock_news_response().to_string())
            .expect(1)
            .create();

        let list = fetcher_for(&server).fetch_content_list("rust");

        assert!(list.is_ok(), "fetch failed: {:?}", list.err());
        mock.assert();
    }

    #[test]
    fn the_api_key_header_is_marked_sensitive() {
        let fetcher = NewsApiFetcher::new(KEY.to_string());
        let request = fetcher
            .authenticated_request("http://127.0.0.1:9/v2/everything")
            .expect("request builds")
            .build()
            .expect("request builds");
        let value = request.headers().get("x-api-key").expect("header present");
        assert!(value.is_sensitive());
        // A sensitive header value never renders its content.
        assert!(!format!("{:?}", value).contains(KEY));
    }

    #[test]
    fn a_redirect_is_not_followed_and_the_second_host_receives_nothing() {
        let mut second = Server::new();
        let second_mock = second
            .mock("GET", Matcher::Any)
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(create_mock_news_response().to_string())
            .expect(0)
            .create();

        let mut first = Server::new();
        let first_mock = first
            .mock("GET", "/v2/everything")
            .match_query(Matcher::Any)
            .with_status(302)
            .with_header("location", &format!("{}/v2/everything", second.url()))
            .expect(1)
            .create();

        let result = fetcher_for(&first).fetch_content_list("rust");

        let err = result.expect_err("a 302 must be an error");
        assert!(!err.contains(KEY));
        assert!(err.contains("302"), "error should name the status: {err}");
        first_mock.assert();
        second_mock.assert();
    }

    #[test]
    fn transport_errors_carry_neither_the_key_nor_the_url() {
        // Bind then drop a listener so the port is closed when the fetch connects.
        let port = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
            listener.local_addr().expect("addr").port()
        };
        let fetcher =
            NewsApiFetcher::new(KEY.to_string()).with_base_url(format!("http://127.0.0.1:{port}"));

        let err = fetcher.fetch_content_list("rust").expect_err("closed port");

        assert!(!err.contains(KEY), "{err}");
        assert!(!err.contains(&format!("127.0.0.1:{port}")), "{err}");
        assert!(!err.contains("http://"), "{err}");
    }

    #[test]
    fn a_long_or_control_character_status_is_not_echoed() {
        for status in [
            "A".repeat(300),
            format!("bad{}status\u{1b}[31m", '\n'),
            "not ok".to_string(),
        ] {
            let mut server = Server::new();
            let _mock = server
                .mock("GET", "/v2/everything")
                .match_query(Matcher::Any)
                .with_status(200)
                .with_header("content-type", "application/json")
                .with_body(
                    serde_json::json!({"status": status, "totalResults": 0, "articles": []})
                        .to_string(),
                )
                .create();

            let err = fetcher_for(&server)
                .fetch_content_list("rust")
                .expect_err("non-ok status");

            assert!(err.contains("unexpected status"), "{err}");
            assert!(!err.contains("AAAA"), "{err}");
            assert!(!err.contains("bad"), "{err}");
            assert!(!err.contains("not ok"), "{err}");
        }
    }

    #[test]
    fn a_short_alphanumeric_error_status_is_still_reported() {
        let mut server = Server::new();
        let _mock = server
            .mock("GET", "/v2/everything")
            .match_query(Matcher::Any)
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"status":"error","totalResults":0,"articles":[]}"#)
            .create();

        let err = fetcher_for(&server)
            .fetch_content_list("rust")
            .expect_err("error status");

        assert!(err.contains("error status: error"), "{err}");
    }

    #[test]
    fn an_empty_key_is_refused_before_any_request() {
        let mut server = Server::new();
        let mock = server
            .mock("GET", Matcher::Any)
            .with_status(200)
            .expect(0)
            .create();

        let err = NewsApiFetcher::new(String::new())
            .with_base_url(server.url())
            .fetch_content_list("rust")
            .expect_err("empty key");

        assert!(err.contains("key"), "{err}");
        assert!(err.contains("empty"), "{err}");
        mock.assert();
    }

    #[test]
    fn a_key_with_invalid_header_bytes_is_refused_before_any_request() {
        for bad in [
            "sekrit\nvalue",
            "sekrit\rvalue",
            "sekrit\u{1}value",
            "sekrit\u{7f}value",
        ] {
            let mut server = Server::new();
            let mock = server
                .mock("GET", Matcher::Any)
                .with_status(200)
                .expect(0)
                .create();

            let err = NewsApiFetcher::new(bad.to_string())
                .with_base_url(server.url())
                .fetch_content_list("rust")
                .expect_err("invalid header bytes");

            assert!(!err.contains("sekrit"), "{err}");
            assert!(!err.contains(&server.url()), "{err}");
            mock.assert();
        }
    }

    #[test]
    fn two_clones_fetching_from_two_threads_each_send_one_header() {
        let mut server = Server::new();
        let seen = std::sync::Arc::new(AtomicUsize::new(0));
        let counter = std::sync::Arc::clone(&seen);
        let mock = server
            .mock("GET", "/v2/everything")
            .match_query(Matcher::Any)
            .match_request(move |req| {
                counter.fetch_add(1, Ordering::SeqCst);
                req.header("x-api-key").len() == 1
            })
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(create_mock_news_response().to_string())
            .expect(2)
            .create();

        let fetcher = fetcher_for(&server);
        let handles: Vec<_> = (0..2)
            .map(|_| {
                let clone = fetcher.clone();
                std::thread::spawn(move || clone.fetch_content_list("rust"))
            })
            .collect();
        for handle in handles {
            assert!(handle.join().expect("thread").is_ok());
        }

        mock.assert();
        assert!(seen.load(Ordering::SeqCst) >= 2);
    }
}
