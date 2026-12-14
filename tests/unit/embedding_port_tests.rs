use paladin_ports::output::embedding_port::{Embedding, EmbeddingError};

#[cfg(test)]
mod embedding_error_tests {
    use super::*;

    #[test]
    fn test_network_error_display() {
        let error = EmbeddingError::NetworkError("Connection timeout".to_string());
        assert_eq!(error.to_string(), "Network error: Connection timeout");
    }

    #[test]
    fn test_rate_limited_error_display() {
        let error = EmbeddingError::RateLimited("Too many requests".to_string());
        assert_eq!(error.to_string(), "Rate limited: Too many requests");
    }

    #[test]
    fn test_invalid_input_error_display() {
        let error = EmbeddingError::InvalidInput("Empty text".to_string());
        assert_eq!(error.to_string(), "Invalid input: Empty text");
    }

    #[test]
    fn test_provider_error_display() {
        let error = EmbeddingError::ProviderError("API key invalid".to_string());
        assert_eq!(error.to_string(), "Provider error: API key invalid");
    }

    #[test]
    fn test_error_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<EmbeddingError>();
    }
}

#[cfg(test)]
mod embedding_tests {
    use super::*;

    #[test]
    fn test_embedding_new_sets_fields_and_no_token_count() {
        let embedding = Embedding::new(vec![0.1, 0.2], "m", 2);

        assert_eq!(embedding.vector, vec![0.1, 0.2]);
        assert_eq!(embedding.model, "m");
        assert_eq!(embedding.dimension, 2);
        assert_eq!(embedding.token_count, None);

        // `model` accepts any `impl Into<String>`, and `dimension` is explicit:
        // it is never derived from the vector length.
        let pinned = Embedding::new(vec![1.0, 2.0], String::from("m"), 3);
        assert_eq!(pinned.model, "m");
        assert_eq!(pinned.dimension, 3);
        assert_eq!(pinned.vector.len(), 2);
    }

    #[test]
    fn test_embedding_with_token_count() {
        let embedding = Embedding::new(vec![1.0], "m", 1).with_token_count(7);

        assert_eq!(embedding.token_count, Some(7));
        assert_eq!(embedding.vector, vec![1.0]);
        assert_eq!(embedding.model, "m");
        assert_eq!(embedding.dimension, 1);
    }

    #[test]
    fn test_embedding_truncated_defaults_false() {
        let embedding = Embedding::new(vec![1.0], "m", 1);

        assert!(!embedding.truncated);
    }

    #[test]
    fn test_embedding_with_truncated() {
        let embedding = Embedding::new(vec![1.0], "m", 1).with_truncated(true);

        assert!(embedding.truncated);
        assert_eq!(embedding.token_count, None);
        assert!(!embedding.with_truncated(false).truncated);
    }

    #[test]
    fn test_embedding_without_truncated_key_deserialises_false() {
        // JSON written before the `truncated` field existed carries no such key.
        let legacy = r#"{"vector":[1.0],"model":"m","dimension":1,"token_count":null}"#;

        let embedding: Embedding = serde_json::from_str(legacy).unwrap();

        assert!(!embedding.truncated);
        assert_eq!(embedding.vector, vec![1.0]);
        assert_eq!(embedding.model, "m");
    }

    #[test]
    fn test_embedding_truncated_round_trips() {
        let embedding = Embedding::new(vec![1.0], "m", 1).with_truncated(true);

        let json = serde_json::to_string(&embedding).unwrap();
        assert!(json.contains("\"truncated\":true"), "json was {json}");

        let back: Embedding = serde_json::from_str(&json).unwrap();
        assert!(back.truncated);
    }

    #[test]
    fn test_embedding_creation() {
        let vector = vec![0.1, 0.2, 0.3];
        let embedding = Embedding::new(vector.clone(), "test-model", 3).with_token_count(10);

        assert_eq!(embedding.vector, vector);
        assert_eq!(embedding.model, "test-model");
        assert_eq!(embedding.dimension, 3);
        assert_eq!(embedding.token_count, Some(10));
    }

    #[test]
    fn test_embedding_without_token_count() {
        let embedding = Embedding::new(vec![0.5, 0.6], "model-2", 2);

        assert_eq!(embedding.dimension, 2);
        assert_eq!(embedding.token_count, None);
    }

    #[test]
    fn test_embedding_serialization() {
        let embedding = Embedding::new(vec![1.0, 2.0, 3.0], "gpt-embed", 3).with_token_count(5);

        let json = serde_json::to_string(&embedding).unwrap();
        let deserialized: Embedding = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.vector, embedding.vector);
        assert_eq!(deserialized.model, embedding.model);
        assert_eq!(deserialized.dimension, embedding.dimension);
        assert_eq!(deserialized.token_count, embedding.token_count);
    }

    #[test]
    fn test_embedding_clone() {
        let original = Embedding::new(vec![0.1, 0.2], "test", 2).with_token_count(1);

        let cloned = original.clone();
        assert_eq!(cloned.vector, original.vector);
        assert_eq!(cloned.model, original.model);
        assert_eq!(cloned.dimension, original.dimension);
    }

    #[test]
    fn test_embedding_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Embedding>();
    }
}
