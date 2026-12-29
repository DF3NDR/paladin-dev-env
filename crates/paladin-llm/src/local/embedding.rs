//! Offline local embedder: [`LocalEmbeddingAdapter`] serves [`EmbeddingPort`] from model files and
//! an ONNX Runtime shared library that already sit on the operator's disk.
//!
//! # What it does, and what it refuses
//!
//! - **Downloads nothing.** `fastembed` is built with its default features off, so the model hub
//!   client is not in the build; only `TextEmbedding::try_new_from_user_defined` is used, which
//!   takes bytes the adapter already holds. A separate, explicit setup step (outside this crate)
//!   places the files; a missing file is refused with a message that says so.
//! - **Checks every file before use.** Each of the model files is read once, its size and sha256
//!   are compared with the pinned [`LocalModelSpec`], and the very bytes that were hashed are the
//!   bytes handed to `fastembed`. A missing, short, altered or symlinked file is refused, naming
//!   the file and (for an altered one) the pinned and the actual digest. The runtime library is
//!   hashed the same way (streaming) and loaded with `ort::init_from(<verified path>)`; the
//!   loader-path environment variable of the `ort` crate is never consulted.
//! - **Refuses to run with telemetry on, on every platform.** Since ONNX Runtime 1.29 the
//!   official builds, Linux included, ship the 1DS telemetry uploader on by default
//!   (`docs/Privacy.md` and `onnxruntime/core/platform/telemetry_environment.h` at
//!   `microsoft/onnxruntime` tag `v1.31.0`). `ORT_DISABLE_TELEMETRY` set before the runtime
//!   initialises is the only complete opt-out; the API switch (`with_telemetry(false)`, which this
//!   adapter also calls) reaches `DisableTelemetryEvents` and is partial, because a minimal
//!   initialization event may already have been sent. The adapter accepts exactly `1`, although
//!   ONNX Runtime itself also accepts `true`, `yes`, `on` and `y`. ONNX Runtime also latches
//!   telemetry off when CI variables are set, so a quiet CI run is not evidence that the guard
//!   works. This crate forbids `unsafe`, and setting an environment variable is `unsafe`, so the
//!   adapter cannot set the variable: it refuses to construct unless the host already did.
//! - **Names its model with the revision, and nothing enforces it.**
//!   [`LocalModelSpec::model_name`] is `local:<model id>@<40-hex revision>`, so the identity string
//!   differs per model and per pinned revision. Nothing in Sanctum or Garrison stores or compares
//!   that string (only the vector dimension is checked), so mixing embedders in one collection is
//!   unsafe: similarities between vectors of different models or revisions are meaningless. Rebuild
//!   a collection after any embedder or pin change.
//! - **Reports the real token count and whether the text was cut.** Every [`Embedding`] has
//!   `token_count = Some(n)`, where `n` is the uncapped number of tokens of the whole input in the
//!   pinned `tokenizer.json`, special tokens (`[CLS]`, `[SEP]`) included, and `truncated` is true
//!   exactly when `n` exceeds [`LocalModelSpec::max_length`] (512 for [`LOCAL_BGE_SMALL_SPEC`]);
//!   the vector itself is computed from the first 512 tokens. `fastembed` 7.1.0 truncates inside
//!   its own tokenizer and discards the encoding, so the count cannot be had from the embedding
//!   call: the adapter tokenizes every text a second time, count-only (a clone of the model's
//!   tokenizer with truncation and padding off). This deliberately departs from "tokenize once"
//!   (D-06, amended 2026-12-14); the cost is one more linear pass per text.
//!
//! The library is loaded once per process: the first verified path wins, and a later adapter that
//! names a different path is refused rather than silently served by the first library. The check
//! of the recorded path, the load, and the recording of the path happen atomically under one
//! process-wide lock, so two constructions racing with different paths cannot both load a library.
//!
//! Inference runs on `spawn_blocking` behind a `Mutex`; no guard is held across an `.await`.

use async_trait::async_trait;
use paladin_ports::output::embedding_port::{Embedding, EmbeddingError, EmbeddingPort};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Name of the environment variable that must be `1` before the adapter will load the library.
const TELEMETRY_VARIABLE: &str = "ORT_DISABLE_TELEMETRY";

/// Texts per inference call (the length-sorted sub-batch size).
const SUB_BATCH: usize = 8;

/// The one runtime library path this process has loaded (first verified path wins). Held by
/// [`claim_runtime`] across the check, the load and the record, so they are one atomic step.
static RUNTIME_CLAIM: Mutex<Option<PathBuf>> = Mutex::new(None);

/// One pinned model file: its path under the model directory, exact size and sha256 (lowercase hex).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelFileSpec {
    /// Path relative to the model directory, for example `onnx/model.onnx`.
    pub path: &'static str,
    /// Exact size in bytes.
    pub size: u64,
    /// Lowercase hex sha256 of the file.
    pub sha256: &'static str,
}

/// The pinned ONNX Runtime shared library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeLibrarySpec {
    /// ONNX Runtime release, for example `1.31.0`.
    pub version: &'static str,
    /// File name of the shared library as shipped, for example `libonnxruntime.so.1.31.0`.
    pub file: &'static str,
    /// Exact size in bytes.
    pub size: u64,
    /// Lowercase hex sha256 of the file.
    pub sha256: &'static str,
}

/// How token vectors are pooled into one text vector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LocalPooling {
    /// The first (classification) token's vector.
    Cls,
}

/// Everything that identifies one local model: its files, geometry and runtime library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalModelSpec {
    /// Model identifier, for example `BAAI/bge-small-en-v1.5`.
    pub model_id: &'static str,
    /// The 40-hex commit the files are pinned to.
    pub revision: &'static str,
    /// The pinned files: the ONNX graph and the four tokenizer files.
    pub files: &'static [ModelFileSpec],
    /// Vector dimension.
    pub dimension: usize,
    /// Token window (longer inputs are truncated by the tokenizer).
    pub max_length: usize,
    /// Pooling used to build one vector per text.
    pub pooling: LocalPooling,
    /// Whether vectors are L2-normalised.
    pub normalize: bool,
    /// Prefix the model expects on a query (not applied by the adapter), if any.
    pub query_prefix: Option<&'static str>,
    /// The pinned ONNX Runtime shared library.
    pub runtime: RuntimeLibrarySpec,
}

impl LocalModelSpec {
    /// The identity recorded on every [`Embedding`]: `local:<model id>@<revision>`.
    #[must_use]
    pub fn model_name(&self) -> String {
        format!("local:{}@{}", self.model_id, self.revision)
    }
}

/// `BAAI/bge-small-en-v1.5` (MIT) pinned to one commit, with ONNX Runtime 1.31.0.
///
/// 384 dimensions, 512-token window, CLS pooling, L2-normalised, no query prefix.
///
/// The runtime pin is the `libonnxruntime.so.1.31.0` member of the `onnxruntime-linux-x64-1.31.0.tgz`
/// GitHub release asset (D-10): 29,345,384 bytes, Linux x86_64 only, needing glibc 2.28 or newer
/// (measured on the extracted library).
pub const LOCAL_BGE_SMALL_SPEC: LocalModelSpec = LocalModelSpec {
    model_id: "BAAI/bge-small-en-v1.5",
    revision: "5c38ec7c405ec4b44b94cc5a9bb96e735b38267a",
    files: &[
        ModelFileSpec {
            path: "onnx/model.onnx",
            size: 133_093_490,
            sha256: "828e1496d7fabb79cfa4dcd84fa38625c0d3d21da474a00f08db0f559940cf35",
        },
        ModelFileSpec {
            path: "tokenizer.json",
            size: 711_396,
            sha256: "d241a60d5e8f04cc1b2b3e9ef7a4921b27bf526d9f6050ab90f9267a1f9e5c66",
        },
        ModelFileSpec {
            path: "config.json",
            size: 743,
            sha256: "094f8e891b932f2000c92cfc663bac4c62069f5d8af5b5278c4306aef3084750",
        },
        ModelFileSpec {
            path: "special_tokens_map.json",
            size: 125,
            sha256: "b6d346be366a7d1d48332dbc9fdf3bf8960b5d879522b7799ddba59e76237ee3",
        },
        ModelFileSpec {
            path: "tokenizer_config.json",
            size: 366,
            sha256: "9261e7d79b44c8195c1cada2b453e55b00aeb81e907a6664974b4d7776172ab3",
        },
    ],
    dimension: 384,
    max_length: 512,
    pooling: LocalPooling::Cls,
    normalize: true,
    query_prefix: None,
    runtime: RuntimeLibrarySpec {
        version: "1.31.0",
        file: "libonnxruntime.so.1.31.0",
        size: 29_345_384,
        sha256: "469849977cb60744ea160927e1a3a0643fd4c55c0aff743251c6d293402e334e",
    },
};

/// Where the adapter finds its files.
#[derive(Debug, Clone)]
pub struct LocalEmbeddingConfig {
    /// Directory holding the model files at the paths named by the spec.
    pub model_dir: PathBuf,
    /// Absolute path of the ONNX Runtime shared library.
    pub runtime_path: PathBuf,
    /// ONNX Runtime intra-op threads; `None` is `min(4, available cores)`.
    pub intra_threads: Option<usize>,
}

/// Why the local embedder refused to load or to run.
///
/// [`LocalEmbeddingAdapter::try_new`] and [`LocalEmbeddingAdapter::try_new_with_env`] return this
/// type typed (D-01), so a caller can match the variant that names the failing artifact and cause.
/// The [`EmbeddingPort`] path flattens every variant to [`EmbeddingError::ProviderError`] carrying
/// this text; no variant is ever mapped to a transient port error. [`is_permanent`](Self::is_permanent)
/// says whether retrying the same setup can succeed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum LocalEmbeddingError {
    /// `ORT_DISABLE_TELEMETRY` is not `1` in the environment.
    #[error(
        "{TELEMETRY_VARIABLE} must be 1 before the local embedder loads ONNX Runtime (found {found}); \
         the official runtime reports to its vendor unless this variable is set before it starts \
         (docs/Privacy.md and onnxruntime/core/platform/telemetry_environment.h at \
         microsoft/onnxruntime tag v1.31.0); the API switch with_telemetry(false) is partial and \
         is not a substitute"
    )]
    TelemetryNotDisabled {
        /// What the lookup returned, or `unset`.
        found: String,
    },
    /// A pinned file is not on disk.
    #[error(
        "local embedder file {path} is missing; run the explicit local-embedder setup step to place \
         it (nothing is downloaded at run time)"
    )]
    FileMissing {
        /// The file that is missing.
        path: String,
    },
    /// A pinned file is a symlink or not a regular file.
    #[error("local embedder file {path} is a symlink or not a regular file; refusing to load it")]
    FileNotRegular {
        /// The refused file.
        path: String,
    },
    /// A pinned file has the wrong size.
    #[error(
        "local embedder file {path} has size {actual} bytes, pinned size {pinned}; refusing to load it"
    )]
    FileSize {
        /// The refused file.
        path: String,
        /// Pinned size.
        pinned: u64,
        /// Size found.
        actual: u64,
    },
    /// A pinned file has the wrong sha256.
    #[error(
        "local embedder file {path} has sha256 {actual}, pinned sha256 {pinned}; refusing to load it"
    )]
    FileDigest {
        /// The refused file.
        path: String,
        /// Pinned digest.
        pinned: String,
        /// Digest found.
        actual: String,
    },
    /// A file could not be read.
    ///
    /// Classified permanent per D-02: an operating-system read error that looks transient still
    /// needs the operator to look at the disk or the permissions before a retry means anything.
    #[error("cannot read local embedder file {path}: {reason}")]
    FileUnreadable {
        /// The file.
        path: String,
        /// The operating-system reason.
        reason: String,
    },
    /// The pinned ONNX Runtime library is not on disk.
    #[error(
        "ONNX Runtime library {path} is missing; the local embedder supports Linux x86_64 only and \
         the explicit local-embedder setup step places the library (nothing is downloaded at run \
         time); refusing to load it"
    )]
    RuntimeLibraryMissing {
        /// The library file that is missing.
        path: String,
    },
    /// The ONNX Runtime library has the wrong size.
    #[error(
        "ONNX Runtime library {path} has size {actual} bytes, pinned size {pinned} (the library \
         from {artifact}; Linux x86_64 only); refusing to load it"
    )]
    RuntimeLibrarySize {
        /// The refused library.
        path: String,
        /// Pinned size.
        pinned: u64,
        /// Size found.
        actual: u64,
        /// The pinned release artifact the library comes from, `onnxruntime-linux-x64-<version>.tgz`.
        artifact: String,
    },
    /// The ONNX Runtime library has the wrong sha256.
    #[error(
        "ONNX Runtime library {path} has sha256 {actual}, pinned sha256 {pinned} (the library \
         from {artifact}; Linux x86_64 only); refusing to load it"
    )]
    RuntimeLibraryDigest {
        /// The refused library.
        path: String,
        /// Pinned digest.
        pinned: String,
        /// Digest found.
        actual: String,
        /// The pinned release artifact the library comes from, `onnxruntime-linux-x64-<version>.tgz`.
        artifact: String,
    },
    /// This host is not Linux x86_64, the only platform the pinned runtime library serves.
    #[error(
        "the local embedder supports Linux x86_64 only because its pinned ONNX Runtime library is \
         the linux-x64 build; this host is {os} {arch}; arm64, macOS and Windows need per-platform \
         pins that do not exist yet; refusing to load"
    )]
    PlatformUnsupported {
        /// The operating system found (`std::env::consts::OS`).
        os: String,
        /// The architecture found (`std::env::consts::ARCH`).
        arch: String,
    },
    /// The runtime library path is not usable.
    #[error("ONNX Runtime library path {path}: {reason}")]
    RuntimePath {
        /// The path as given.
        path: String,
        /// Why it was refused.
        reason: String,
    },
    /// ONNX Runtime refused to load from the verified path.
    #[error("ONNX Runtime refused to load from {path}: {reason}")]
    RuntimeLoad {
        /// The verified path.
        path: String,
        /// The loader's reason.
        reason: String,
    },
    /// The model could not be built from the verified bytes.
    #[error("local embedding model failed to load: {0}")]
    ModelLoad(String),
    /// Inference failed or returned a malformed result.
    #[error("local embedding inference failed: {0}")]
    Inference(String),
    /// The worker thread failed or its lock was poisoned.
    #[error("local embedding worker failed: {0}")]
    Worker(String),
}

impl LocalEmbeddingError {
    /// True when retrying with the same files, library and environment cannot succeed: every
    /// setup refusal, which the operator must fix. False for [`Inference`](Self::Inference) and
    /// [`Worker`](Self::Worker), which concern one call.
    ///
    /// The match is exhaustive with no wildcard arm, so a new variant forces a classification
    /// decision here (the shape of `LlmError::transience`).
    #[must_use]
    pub fn is_permanent(&self) -> bool {
        match self {
            // Setup refusals: the operator must change the environment, the files or the library.
            LocalEmbeddingError::TelemetryNotDisabled { .. } => true,
            LocalEmbeddingError::FileMissing { .. } => true,
            LocalEmbeddingError::FileNotRegular { .. } => true,
            LocalEmbeddingError::FileSize { .. } => true,
            LocalEmbeddingError::FileDigest { .. } => true,
            // D-02: classified permanent even though an OS read error can be transient.
            LocalEmbeddingError::FileUnreadable { .. } => true,
            LocalEmbeddingError::RuntimeLibraryMissing { .. } => true,
            LocalEmbeddingError::RuntimeLibrarySize { .. } => true,
            LocalEmbeddingError::RuntimeLibraryDigest { .. } => true,
            LocalEmbeddingError::PlatformUnsupported { .. } => true,
            LocalEmbeddingError::RuntimePath { .. } => true,
            LocalEmbeddingError::RuntimeLoad { .. } => true,
            LocalEmbeddingError::ModelLoad(_) => true,
            // Per-call failures: one embedding call failed, the adapter itself is still set up.
            LocalEmbeddingError::Inference(_) => false,
            LocalEmbeddingError::Worker(_) => false,
        }
    }
}

impl From<LocalEmbeddingError> for EmbeddingError {
    fn from(error: LocalEmbeddingError) -> Self {
        EmbeddingError::ProviderError(error.to_string())
    }
}

/// Lowercase hex sha256 of `bytes`.
fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Refuse unless the host already set `ORT_DISABLE_TELEMETRY=1`.
///
/// Unconditional on every platform, never optional. Source: `docs/Privacy.md` and
/// `onnxruntime/core/platform/telemetry_environment.h` at `microsoft/onnxruntime` tag `v1.31.0`
/// (official builds ship the uploader on by default; the environment variable is the only
/// complete opt-out and the API switch `with_telemetry(false)` is partial). ONNX Runtime accepts
/// `1`, `true`, `yes`, `on` and `y`; this guard asks for exactly `1`.
fn check_telemetry_disabled(
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<(), LocalEmbeddingError> {
    match lookup(TELEMETRY_VARIABLE) {
        Some(value) if value == "1" => Ok(()),
        Some(value) => Err(LocalEmbeddingError::TelemetryNotDisabled {
            found: format!("{value:?}"),
        }),
        None => Err(LocalEmbeddingError::TelemetryNotDisabled {
            found: "unset".to_string(),
        }),
    }
}

/// `symlink_metadata` of `path`, refusing a missing file, a symlink and anything not a regular file.
fn regular_file_size(path: &Path, shown: &str) -> Result<u64, LocalEmbeddingError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            LocalEmbeddingError::FileMissing {
                path: shown.to_string(),
            }
        } else {
            LocalEmbeddingError::FileUnreadable {
                path: shown.to_string(),
                reason: error.to_string(),
            }
        }
    })?;
    if !metadata.file_type().is_file() {
        return Err(LocalEmbeddingError::FileNotRegular {
            path: shown.to_string(),
        });
    }
    Ok(metadata.len())
}

fn unreadable(shown: &str, error: &std::io::Error) -> LocalEmbeddingError {
    LocalEmbeddingError::FileUnreadable {
        path: shown.to_string(),
        reason: error.to_string(),
    }
}

/// Read one pinned file once and check its size and sha256 against the pin.
fn read_verified(dir: &Path, pin: &ModelFileSpec) -> Result<Vec<u8>, LocalEmbeddingError> {
    let path = dir.join(pin.path);
    let shown = pin.path;
    let on_disk = regular_file_size(&path, shown)?;
    if on_disk != pin.size {
        return Err(LocalEmbeddingError::FileSize {
            path: shown.to_string(),
            pinned: pin.size,
            actual: on_disk,
        });
    }
    let file = std::fs::File::open(&path).map_err(|e| unreadable(shown, &e))?;
    // Bound the read at one byte past the pin so a file that grew after the metadata check cannot
    // exhaust memory.
    let mut bytes = Vec::with_capacity(usize::try_from(pin.size).unwrap_or(0));
    file.take(pin.size.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| unreadable(shown, &e))?;
    let actual_size = bytes.len() as u64;
    if actual_size != pin.size {
        return Err(LocalEmbeddingError::FileSize {
            path: shown.to_string(),
            pinned: pin.size,
            actual: actual_size,
        });
    }
    let actual = sha256_hex(&bytes);
    if actual != pin.sha256 {
        return Err(LocalEmbeddingError::FileDigest {
            path: shown.to_string(),
            pinned: pin.sha256.to_string(),
            actual,
        });
    }
    Ok(bytes)
}

/// The release artifact the pinned library is a member of: `onnxruntime-linux-x64-<version>.tgz`.
fn runtime_artifact(pin: &RuntimeLibrarySpec) -> String {
    format!("onnxruntime-linux-x64-{}.tgz", pin.version)
}

/// Refuse any host other than Linux x86_64, the only build the pinned library serves (D-08).
///
/// The host is passed in rather than read here, so the check is testable and the module compiles
/// on every host; production passes the standard library's compile-time constants.
fn check_platform(os: &str, arch: &str) -> Result<(), LocalEmbeddingError> {
    if os == "linux" && arch == "x86_64" {
        Ok(())
    } else {
        Err(LocalEmbeddingError::PlatformUnsupported {
            os: os.to_string(),
            arch: arch.to_string(),
        })
    }
}

/// Hash the runtime library (streaming) and check size and sha256 against the pin.
///
/// Refusals carry the `Runtime*` variants, distinct from the model-file variants, so an operator
/// can tell the library from a model file by the variant alone.
fn verify_runtime_library(
    path: &Path,
    pin: &RuntimeLibrarySpec,
) -> Result<(), LocalEmbeddingError> {
    let shown = pin.file;
    if !path.is_absolute() {
        return Err(LocalEmbeddingError::RuntimePath {
            path: path.display().to_string(),
            reason: "must be an absolute path".to_string(),
        });
    }
    let on_disk = regular_file_size(path, shown).map_err(|error| match error {
        LocalEmbeddingError::FileMissing { path } => {
            LocalEmbeddingError::RuntimeLibraryMissing { path }
        }
        other => other,
    })?;
    if on_disk != pin.size {
        return Err(LocalEmbeddingError::RuntimeLibrarySize {
            path: shown.to_string(),
            pinned: pin.size,
            actual: on_disk,
            artifact: runtime_artifact(pin),
        });
    }
    let mut file = std::fs::File::open(path).map_err(|e| unreadable(shown, &e))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 1 << 20];
    let mut total: u64 = 0;
    loop {
        let read = file.read(&mut buffer).map_err(|e| unreadable(shown, &e))?;
        if read == 0 {
            break;
        }
        total = total.saturating_add(read as u64);
        if let Some(chunk) = buffer.get(..read) {
            hasher.update(chunk);
        }
    }
    if total != pin.size {
        return Err(LocalEmbeddingError::RuntimeLibrarySize {
            path: shown.to_string(),
            pinned: pin.size,
            actual: total,
            artifact: runtime_artifact(pin),
        });
    }
    let actual = hex(&hasher.finalize());
    if actual != pin.sha256 {
        return Err(LocalEmbeddingError::RuntimeLibraryDigest {
            path: shown.to_string(),
            pinned: pin.sha256.to_string(),
            actual,
            artifact: runtime_artifact(pin),
        });
    }
    Ok(())
}

/// The inference seam.
///
/// `embed` returns one raw vector and one uncapped token count per input text, in input order. The
/// count is the number of tokens of the whole text (special tokens included) before any
/// truncation to the model window, so it can exceed the window; it is never capped or estimated.
trait EmbedBackend {
    fn embed(&mut self, texts: &[&str]) -> Result<Vec<(Vec<f32>, usize)>, String>;
}

/// Counts the tokens of one text with the pinned tokenizer, truncation and padding off.
type TokenCounter = Box<dyn Fn(&str) -> Result<usize, String> + Send>;

/// The real backend: a `fastembed` text model built from verified bytes.
///
/// # Token counts: a second, count-only tokenization
///
/// `fastembed` 7.1.0 tokenizes each text with truncation to the model window and padding on, and
/// then discards the encoding, so the real length of a text is not available from its `embed`
/// call. `count` therefore tokenizes every text a second time, with a clone of the model's own
/// tokenizer taken once after load (public field `TextEmbedding::tokenizer`) with truncation and
/// padding switched off, and reports the length of `encode(text, true)`. That count is the true
/// pre-truncation length in tokens of the pinned `tokenizer.json` and includes the special tokens
/// (`[CLS]` and `[SEP]`). It is not capped at the window: it is how the adapter knows a text was
/// cut (D-06, amended 2026-12-14). The cost is one more linear pass over each text.
struct FastembedBackend {
    model: fastembed::TextEmbedding,
    count: TokenCounter,
}

impl EmbedBackend for FastembedBackend {
    fn embed(&mut self, texts: &[&str]) -> Result<Vec<(Vec<f32>, usize)>, String> {
        let vectors = self
            .model
            .embed(texts, Some(SUB_BATCH))
            .map_err(|error| error.to_string())?;
        if vectors.len() != texts.len() {
            return Err(format!(
                "the model returned {} vectors for {} texts",
                vectors.len(),
                texts.len()
            ));
        }
        vectors
            .into_iter()
            .zip(texts)
            .map(|(vector, text)| Ok((vector, (self.count)(text)?)))
            .collect()
    }
}

fn take_file(
    loaded: &mut Vec<(&'static str, Vec<u8>)>,
    path: &str,
) -> Result<Vec<u8>, LocalEmbeddingError> {
    let position = loaded.iter().position(|(name, _)| *name == path);
    match position {
        Some(index) => Ok(loaded.swap_remove(index).1),
        None => Err(LocalEmbeddingError::ModelLoad(format!(
            "the model spec does not pin {path}"
        ))),
    }
}

/// Claim the process-wide runtime library slot for `path` and run `load` while holding it.
///
/// A recorded path different from `path` is refused with [`LocalEmbeddingError::RuntimePath`]
/// without calling `load`. Otherwise `load` runs under the lock and `path` is recorded only when it
/// returns `Ok`, so a failed load claims nothing and the check, the load and the record cannot
/// interleave with another construction. A poisoned lock is [`LocalEmbeddingError::Worker`].
fn claim_runtime(
    slot: &Mutex<Option<PathBuf>>,
    path: &Path,
    load: impl FnOnce() -> Result<(), LocalEmbeddingError>,
) -> Result<(), LocalEmbeddingError> {
    let mut recorded = slot
        .lock()
        .map_err(|error| LocalEmbeddingError::Worker(error.to_string()))?;
    if let Some(already) = recorded.as_deref()
        && already != path
    {
        return Err(LocalEmbeddingError::RuntimePath {
            path: path.display().to_string(),
            reason: format!(
                "ONNX Runtime was already loaded from {} in this process",
                already.display()
            ),
        });
    }
    load()?;
    if recorded.is_none() {
        *recorded = Some(path.to_path_buf());
    }
    Ok(())
}

/// Verify every file, load the runtime, and build the model. Runs on a blocking thread.
fn load_backend(
    config: &LocalEmbeddingConfig,
    spec: &'static LocalModelSpec,
) -> Result<Box<dyn EmbedBackend + Send>, LocalEmbeddingError> {
    load_backend_for_host(config, spec, std::env::consts::OS, std::env::consts::ARCH)
}

/// [`load_backend`] for an explicit host. The platform check runs after the model files and
/// before the runtime library, so fixture-file tests need no particular host.
fn load_backend_for_host(
    config: &LocalEmbeddingConfig,
    spec: &'static LocalModelSpec,
    os: &str,
    arch: &str,
) -> Result<Box<dyn EmbedBackend + Send>, LocalEmbeddingError> {
    let mut loaded: Vec<(&'static str, Vec<u8>)> = Vec::new();
    for pin in spec.files {
        loaded.push((pin.path, read_verified(&config.model_dir, pin)?));
    }
    check_platform(os, arch)?;
    verify_runtime_library(&config.runtime_path, &spec.runtime)?;

    claim_runtime(&RUNTIME_CLAIM, &config.runtime_path, || {
        let builder = ort::init_from(&config.runtime_path).map_err(|error| {
            LocalEmbeddingError::RuntimeLoad {
                path: config.runtime_path.display().to_string(),
                reason: error.to_string(),
            }
        })?;
        // Second, partial switch: `with_telemetry(false)` reaches `DisableTelemetryEvents`, but a
        // minimal initialization event may already have been sent, so it never replaces the
        // `ORT_DISABLE_TELEMETRY=1` guard (docs/Privacy.md and
        // onnxruntime/core/platform/telemetry_environment.h, microsoft/onnxruntime tag v1.31.0).
        // The first committed environment is the process-wide one; a repeat commit is a no-op.
        let _first_commit = builder.with_telemetry(false).commit();
        Ok(())
    })?;

    let files = fastembed::TokenizerFiles {
        tokenizer_file: take_file(&mut loaded, "tokenizer.json")?,
        config_file: take_file(&mut loaded, "config.json")?,
        special_tokens_map_file: take_file(&mut loaded, "special_tokens_map.json")?,
        tokenizer_config_file: take_file(&mut loaded, "tokenizer_config.json")?,
    };
    let onnx = take_file(&mut loaded, "onnx/model.onnx")?;
    let pooling = match spec.pooling {
        LocalPooling::Cls => fastembed::Pooling::Cls,
    };
    let model = fastembed::UserDefinedEmbeddingModel::new(onnx, files).with_pooling(pooling);
    let threads = config.intra_threads.unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map(std::num::NonZeroUsize::get)
            .unwrap_or(1)
            .min(4)
    });
    let options = fastembed::InitOptionsUserDefined::new()
        .with_max_length(spec.max_length)
        .with_intra_threads(threads.max(1));
    let text_model = fastembed::TextEmbedding::try_new_from_user_defined(model, options)
        .map_err(|error| LocalEmbeddingError::ModelLoad(error.to_string()))?;
    // Count-only tokenizer: a clone of the model's own, with truncation and padding off, so the
    // length it reports is the real pre-truncation token count. It is moved into a boxed closure,
    // so no type of the `tokenizers` crate (not a direct dependency) is named here.
    let mut counter = text_model.tokenizer.clone();
    counter
        .with_truncation(None)
        .map_err(|error| LocalEmbeddingError::ModelLoad(error.to_string()))?;
    counter.with_padding(None);
    let count: TokenCounter = Box::new(move |text| {
        counter
            .encode(text, true)
            .map(|encoding| encoding.len())
            .map_err(|error| error.to_string())
    });
    // `loaded` (any bytes not consumed) and the moved buffers are dropped here.
    Ok(Box::new(FastembedBackend {
        model: text_model,
        count,
    }))
}

/// Embed `texts` in length order, in sub-batches of [`SUB_BATCH`], and return, in the caller's
/// order, each text's vector (checked for size and, when pinned, L2-normalised) with its uncapped
/// token count.
fn run_sorted(
    backend: &Mutex<Box<dyn EmbedBackend + Send>>,
    texts: &[String],
    spec: &LocalModelSpec,
) -> Result<Vec<(Vec<f32>, usize)>, LocalEmbeddingError> {
    let mut order: Vec<usize> = (0..texts.len()).collect();
    order.sort_by_key(|&index| texts.get(index).map_or(0, String::len));
    let mut slots: Vec<Option<(Vec<f32>, usize)>> = vec![None; texts.len()];
    let mut guard = backend
        .lock()
        .map_err(|error| LocalEmbeddingError::Worker(error.to_string()))?;
    for chunk in order.chunks(SUB_BATCH) {
        let refs: Vec<&str> = chunk
            .iter()
            .filter_map(|&index| texts.get(index).map(String::as_str))
            .collect();
        let results = guard.embed(&refs).map_err(LocalEmbeddingError::Inference)?;
        if results.len() != chunk.len() {
            return Err(LocalEmbeddingError::Inference(format!(
                "backend returned {} vectors for {} texts",
                results.len(),
                chunk.len()
            )));
        }
        for (&index, (mut vector, count)) in chunk.iter().zip(results) {
            if vector.len() != spec.dimension {
                return Err(LocalEmbeddingError::Inference(format!(
                    "backend returned a {}-dimension vector, pinned dimension {}",
                    vector.len(),
                    spec.dimension
                )));
            }
            if spec.normalize {
                normalise(&mut vector)?;
            }
            if let Some(slot) = slots.get_mut(index) {
                *slot = Some((vector, count));
            }
        }
    }
    slots
        .into_iter()
        .map(|slot| {
            slot.ok_or_else(|| LocalEmbeddingError::Inference("a text received no vector".into()))
        })
        .collect()
}

fn normalise(vector: &mut [f32]) -> Result<(), LocalEmbeddingError> {
    let norm = vector
        .iter()
        .map(|&x| f64::from(x) * f64::from(x))
        .sum::<f64>()
        .sqrt();
    if !norm.is_finite() || norm < 1e-12 {
        return Err(LocalEmbeddingError::Inference(
            "backend returned a zero or non-finite vector".to_string(),
        ));
    }
    for x in vector.iter_mut() {
        *x = (f64::from(*x) / norm) as f32;
    }
    Ok(())
}

/// Offline [`EmbeddingPort`] adapter over `BAAI/bge-small-en-v1.5` (or another pinned
/// [`LocalModelSpec`]), served by ONNX Runtime from files already on disk.
///
/// Construct it with [`LocalEmbeddingAdapter::try_new`]; see the module documentation for what it
/// verifies and refuses.
pub struct LocalEmbeddingAdapter {
    spec: &'static LocalModelSpec,
    identity: String,
    backend: Arc<Mutex<Box<dyn EmbedBackend + Send>>>,
}

impl std::fmt::Debug for LocalEmbeddingAdapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocalEmbeddingAdapter")
            .field("identity", &self.identity)
            .finish_non_exhaustive()
    }
}

impl LocalEmbeddingAdapter {
    /// Load the pinned [`LOCAL_BGE_SMALL_SPEC`] model from `config`, reading the process
    /// environment for `ORT_DISABLE_TELEMETRY`.
    ///
    /// # Errors
    ///
    /// A typed [`LocalEmbeddingError`]. Every setup refusal below is permanent
    /// ([`LocalEmbeddingError::is_permanent`]): retrying without changing the environment, the
    /// files or the library cannot succeed.
    ///
    /// - [`TelemetryNotDisabled`](LocalEmbeddingError::TelemetryNotDisabled): the variable is not
    ///   exactly `1`.
    /// - [`FileMissing`](LocalEmbeddingError::FileMissing),
    ///   [`FileNotRegular`](LocalEmbeddingError::FileNotRegular),
    ///   [`FileSize`](LocalEmbeddingError::FileSize),
    ///   [`FileDigest`](LocalEmbeddingError::FileDigest),
    ///   [`FileUnreadable`](LocalEmbeddingError::FileUnreadable): a model file fails its pin.
    /// - [`RuntimeLibraryMissing`](LocalEmbeddingError::RuntimeLibraryMissing),
    ///   [`RuntimeLibrarySize`](LocalEmbeddingError::RuntimeLibrarySize),
    ///   [`RuntimeLibraryDigest`](LocalEmbeddingError::RuntimeLibraryDigest),
    ///   [`RuntimePath`](LocalEmbeddingError::RuntimePath),
    ///   [`RuntimeLoad`](LocalEmbeddingError::RuntimeLoad): the runtime library fails its pin or
    ///   cannot be loaded.
    /// - [`ModelLoad`](LocalEmbeddingError::ModelLoad): the model cannot be built from the
    ///   verified bytes.
    /// - [`Worker`](LocalEmbeddingError::Worker): the blocking setup task failed to join. This is
    ///   the one constructor error that is not classified permanent.
    pub async fn try_new(config: LocalEmbeddingConfig) -> Result<Self, LocalEmbeddingError> {
        Self::try_new_with_env(config, &LOCAL_BGE_SMALL_SPEC, |name| {
            std::env::var(name).ok()
        })
        .await
    }

    /// Like [`try_new`](Self::try_new) with an explicit spec and environment lookup.
    ///
    /// With several faults present, the first in this order is reported:
    ///
    /// 1. the telemetry guard ([`LocalEmbeddingError::TelemetryNotDisabled`]);
    /// 2. the five model files, in spec order (presence, then regular file, then size, then
    ///    sha256, for each file in turn);
    /// 3. the platform ([`LocalEmbeddingError::PlatformUnsupported`]);
    /// 4. the runtime library: absolute path, presence, size, then sha256;
    /// 5. the process-wide runtime claim, `ort::init_from` and the model build.
    ///
    /// # Errors
    ///
    /// As [`try_new`](Self::try_new).
    pub async fn try_new_with_env(
        config: LocalEmbeddingConfig,
        spec: &'static LocalModelSpec,
        lookup: impl Fn(&str) -> Option<String> + Send,
    ) -> Result<Self, LocalEmbeddingError> {
        check_telemetry_disabled(&lookup)?;
        let backend = tokio::task::spawn_blocking(move || load_backend(&config, spec))
            .await
            .map_err(|error| LocalEmbeddingError::Worker(error.to_string()))??;
        Ok(Self {
            spec,
            identity: spec.model_name(),
            backend: Arc::new(Mutex::new(backend)),
        })
    }

    /// Embed `texts`, returning one [`Embedding`] per text in caller order.
    ///
    /// Every embedding carries `token_count = Some(n)`, the real, uncapped pre-truncation token
    /// count of its text with special tokens included (a second, count-only tokenization; see the
    /// module documentation), and `truncated == (n > max_length)` (512 for
    /// [`LOCAL_BGE_SMALL_SPEC`]). The vector itself is computed on the first `max_length` tokens.
    async fn embed_many(&self, texts: &[&str]) -> Result<Vec<Embedding>, EmbeddingError> {
        if texts.iter().any(|text| text.trim().is_empty()) {
            return Err(EmbeddingError::InvalidInput(
                "Text cannot be empty".to_string(),
            ));
        }
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let owned: Vec<String> = texts.iter().map(|text| (*text).to_string()).collect();
        let backend = Arc::clone(&self.backend);
        let spec = self.spec;
        let results = tokio::task::spawn_blocking(move || run_sorted(&backend, &owned, spec))
            .await
            .map_err(|error| LocalEmbeddingError::Worker(error.to_string()))??;
        let mut embeddings = Vec::with_capacity(results.len());
        for (vector, raw_count) in results {
            // A count that does not fit `u32` is an error, never a saturated or capped value.
            let count = u32::try_from(raw_count).map_err(|_| {
                LocalEmbeddingError::Inference(format!("token count {raw_count} does not fit u32"))
            })?;
            let dimension = vector.len();
            embeddings.push(
                Embedding::new(vector, self.identity.clone(), dimension)
                    .with_token_count(count)
                    .with_truncated(raw_count > self.spec.max_length),
            );
        }
        Ok(embeddings)
    }
}

#[async_trait]
impl EmbeddingPort for LocalEmbeddingAdapter {
    async fn embed_text(&self, text: &str) -> Result<Embedding, EmbeddingError> {
        let mut embeddings = self.embed_many(&[text]).await?;
        embeddings
            .pop()
            .ok_or_else(|| EmbeddingError::ProviderError("No embeddings returned".to_string()))
    }

    async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Embedding>, EmbeddingError> {
        self.embed_many(texts).await
    }

    fn dimension(&self) -> usize {
        self.spec.dimension
    }

    fn model_name(&self) -> &str {
        &self.identity
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use paladin_ports::output::embedding_port::{EmbeddingError, EmbeddingPort};
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    /// A backend that records each call's batch lengths and encodes every text's byte length as
    /// the hot position of an (unnormalised) 384-dimension vector.
    struct LengthBackend {
        calls: Arc<Mutex<Vec<Vec<usize>>>>,
        scale: f32,
    }

    impl EmbedBackend for LengthBackend {
        fn embed(&mut self, texts: &[&str]) -> Result<Vec<(Vec<f32>, usize)>, String> {
            let lengths: Vec<usize> = texts.iter().map(|t| t.len()).collect();
            self.calls
                .lock()
                .map_err(|e| e.to_string())?
                .push(lengths.clone());
            // The fake's "token count" is the byte length, uncapped.
            Ok(lengths
                .iter()
                .map(|len| {
                    let mut v = vec![0.0_f32; 384];
                    v[*len % 384] = self.scale;
                    (v, *len)
                })
                .collect())
        }
    }

    impl LocalEmbeddingAdapter {
        /// Test constructor: serve the port from a fake backend, no model files.
        fn with_backend(
            spec: &'static LocalModelSpec,
            backend: Box<dyn EmbedBackend + Send>,
        ) -> Self {
            Self {
                spec,
                identity: spec.model_name(),
                backend: Arc::new(Mutex::new(backend)),
            }
        }
    }

    fn fake(scale: f32) -> (LocalEmbeddingAdapter, Arc<Mutex<Vec<Vec<usize>>>>) {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let backend = LengthBackend {
            calls: Arc::clone(&calls),
            scale,
        };
        (
            LocalEmbeddingAdapter::with_backend(&LOCAL_BGE_SMALL_SPEC, Box::new(backend)),
            calls,
        )
    }

    /// Five model files in `dir`, and a spec whose pins are computed from them.
    fn fixture(dir: &Path) -> &'static LocalModelSpec {
        let names = [
            "onnx/model.onnx",
            "tokenizer.json",
            "config.json",
            "special_tokens_map.json",
            "tokenizer_config.json",
        ];
        let mut files = Vec::new();
        for (i, name) in names.iter().enumerate() {
            let bytes = format!("fixture bytes for {name} number {i}").into_bytes();
            let path = dir.join(name);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            std::fs::write(&path, &bytes).expect("write");
            files.push(ModelFileSpec {
                path: name,
                size: bytes.len() as u64,
                sha256: Box::leak(sha256_hex(&bytes).into_boxed_str()),
            });
        }
        Box::leak(Box::new(LocalModelSpec {
            model_id: "test/model",
            revision: "0123456789abcdef0123456789abcdef01234567",
            files: Box::leak(files.into_boxed_slice()),
            dimension: 384,
            max_length: 512,
            pooling: LocalPooling::Cls,
            normalize: true,
            query_prefix: None,
            runtime: RuntimeLibrarySpec {
                version: "0.0.0",
                file: "libonnxruntime.so.0.0.0",
                size: 1,
                sha256: "00",
            },
        }))
    }

    fn config_for(dir: &Path) -> LocalEmbeddingConfig {
        LocalEmbeddingConfig {
            model_dir: dir.to_path_buf(),
            runtime_path: PathBuf::from("/nonexistent/libonnxruntime.so"),
            intra_threads: Some(1),
        }
    }

    fn telemetry_off(name: &str) -> Option<String> {
        (name == "ORT_DISABLE_TELEMETRY").then(|| "1".to_string())
    }

    async fn load_err(spec: &'static LocalModelSpec, dir: &Path) -> LocalEmbeddingError {
        match LocalEmbeddingAdapter::try_new_with_env(config_for(dir), spec, telemetry_off).await {
            Err(error) => error,
            Ok(_) => panic!("loading must have been refused"),
        }
    }

    /// A spec whose runtime pin is the given file's own size and digest (leaked, like `fixture`).
    fn runtime_pin_of(bytes: &[u8]) -> &'static RuntimeLibrarySpec {
        Box::leak(Box::new(RuntimeLibrarySpec {
            version: "0.0.0",
            file: "libonnxruntime.so.0.0.0",
            size: bytes.len() as u64,
            sha256: Box::leak(sha256_hex(bytes).into_boxed_str()),
        }))
    }

    #[test]
    fn identity_carries_the_revision() {
        let name = LOCAL_BGE_SMALL_SPEC.model_name();
        let revision = name
            .strip_prefix("local:BAAI/bge-small-en-v1.5@")
            .expect("identity prefix");
        assert_eq!(revision.len(), 40, "{name}");
        assert!(revision.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
        assert!(name.len() <= 256);
        assert!(!name.chars().any(char::is_control));
        assert_eq!(LOCAL_BGE_SMALL_SPEC.dimension, 384);
        assert_eq!(LOCAL_BGE_SMALL_SPEC.max_length, 512);
        assert!(LOCAL_BGE_SMALL_SPEC.query_prefix.is_none());
        assert_eq!(LOCAL_BGE_SMALL_SPEC.files.len(), 5);
    }

    #[test]
    fn sha256_hex_matches_the_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[tokio::test]
    async fn batch_keeps_caller_order() {
        let (adapter, calls) = fake(3.0);
        let owned: Vec<String> = (0..20)
            .map(|i| "x".repeat(((i * 7) % 19) + 1 + i))
            .collect();
        let texts: Vec<&str> = owned.iter().map(String::as_str).collect();
        let out = adapter.embed_batch(&texts).await.expect("batch");
        assert_eq!(out.len(), texts.len());
        for (text, embedding) in texts.iter().zip(&out) {
            assert_eq!(
                embedding.vector[text.len() % 384].round() as i32,
                1,
                "hot slot"
            );
        }
        let recorded = calls.lock().expect("calls").clone();
        assert!(
            recorded.iter().all(|c| !c.is_empty() && c.len() <= 8),
            "{recorded:?}"
        );
        assert_eq!(recorded.iter().map(Vec::len).sum::<usize>(), 20);
        let flat: Vec<usize> = recorded.concat();
        let mut sorted = flat.clone();
        sorted.sort_unstable();
        assert_eq!(flat, sorted, "sub-batches run in length order");
    }

    #[tokio::test]
    async fn empty_text_is_invalid_input() {
        let (adapter, calls) = fake(1.0);
        assert!(matches!(
            adapter.embed_text("  ").await,
            Err(EmbeddingError::InvalidInput(_))
        ));
        assert!(matches!(
            adapter.embed_batch(&["fine", ""]).await,
            Err(EmbeddingError::InvalidInput(_))
        ));
        assert!(
            adapter
                .embed_batch(&[])
                .await
                .expect("empty batch")
                .is_empty()
        );
        assert!(
            calls.lock().expect("calls").is_empty(),
            "nothing reached the backend"
        );
        // A one-text batch is one embedding, with its count set.
        let one = adapter
            .embed_batch(&["fine"])
            .await
            .expect("one-text batch");
        assert_eq!(one.len(), 1);
        assert_eq!(one.first().and_then(|e| e.token_count), Some(4));
    }

    #[tokio::test]
    async fn token_count_is_reported_for_every_text() {
        let (adapter, _calls) = fake(1.0);
        let single = adapter.embed_text("hello").await.expect("single");
        assert_eq!(single.token_count, Some(5));
        assert!(!single.truncated);
        let batch = adapter
            .embed_batch(&["a", "bb", "ccc"])
            .await
            .expect("batch");
        let counts: Vec<Option<u32>> = batch.iter().map(|e| e.token_count).collect();
        assert_eq!(counts, vec![Some(1), Some(2), Some(3)]);
    }

    #[tokio::test]
    async fn truncated_flips_above_the_window() {
        let (adapter, _calls) = fake(1.0);
        let window = LOCAL_BGE_SMALL_SPEC.max_length;
        for (length, count, truncated) in [
            (window, 512_u32, false),
            (window + 1, 513, true),
            (600, 600, true),
        ] {
            let text = "x".repeat(length);
            let embedding = adapter.embed_text(&text).await.expect("embed");
            assert_eq!(embedding.token_count, Some(count), "length {length}");
            assert_eq!(embedding.truncated, truncated, "length {length}");
        }
    }

    #[tokio::test]
    async fn counts_follow_caller_order() {
        let (adapter, _calls) = fake(1.0);
        let owned: Vec<String> = (0..20)
            .map(|i| "x".repeat(((i * 7) % 19) + 1 + i))
            .collect();
        let texts: Vec<&str> = owned.iter().map(String::as_str).collect();
        let out = adapter.embed_batch(&texts).await.expect("batch");
        assert_eq!(out.len(), texts.len());
        for (text, embedding) in texts.iter().zip(&out) {
            assert_eq!(
                embedding.token_count,
                u32::try_from(text.len()).ok(),
                "each position keeps the count of its own text"
            );
        }
    }

    /// A backend that returns one pair too few, and one whose count cannot be a `u32`.
    struct BadBackend {
        short: bool,
    }

    impl EmbedBackend for BadBackend {
        fn embed(&mut self, texts: &[&str]) -> Result<Vec<(Vec<f32>, usize)>, String> {
            let mut pairs: Vec<(Vec<f32>, usize)> = texts
                .iter()
                .map(|_| {
                    let mut v = vec![0.0_f32; 384];
                    v[0] = 1.0;
                    (v, if self.short { 3 } else { usize::MAX })
                })
                .collect();
            if self.short {
                pairs.pop();
            }
            Ok(pairs)
        }
    }

    #[tokio::test]
    async fn short_count_list_is_an_inference_error() {
        let adapter = LocalEmbeddingAdapter::with_backend(
            &LOCAL_BGE_SMALL_SPEC,
            Box::new(BadBackend { short: true }),
        );
        match adapter.embed_batch(&["one", "two"]).await {
            Err(EmbeddingError::ProviderError(message)) => {
                assert!(message.contains("backend returned"), "{message}");
            }
            other => panic!("expected a provider error, got {other:?}"),
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[tokio::test]
    async fn a_count_that_does_not_fit_u32_is_an_inference_error() {
        let adapter = LocalEmbeddingAdapter::with_backend(
            &LOCAL_BGE_SMALL_SPEC,
            Box::new(BadBackend { short: false }),
        );
        match adapter.embed_text("one").await {
            Err(EmbeddingError::ProviderError(message)) => {
                assert!(message.contains("does not fit u32"), "{message}");
            }
            other => panic!("a count must never saturate or cap: {other:?}"),
        }
    }

    #[tokio::test]
    async fn vectors_are_unit_norm_and_sized() {
        let (adapter, _calls) = fake(7.5);
        let one = adapter.embed_text("hello").await.expect("embed");
        let identity = LOCAL_BGE_SMALL_SPEC.model_name();
        assert_eq!(one.model, identity);
        assert_eq!(adapter.model_name(), identity);
        assert_eq!(one.dimension, 384);
        assert_eq!(adapter.dimension(), 384);
        assert_eq!(one.vector.len(), 384);
        assert_eq!(one.token_count, Some(5));
        assert!(!one.truncated);
        let norm = one.vector.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-5, "norm {norm}");
    }

    #[tokio::test]
    async fn refuses_without_telemetry_disabled() {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = fixture(dir.path());
        for lookup in [
            (|_: &str| None) as fn(&str) -> Option<String>,
            |name: &str| (name == "ORT_DISABLE_TELEMETRY").then(|| "0".to_string()),
            |name: &str| (name == "ORT_DISABLE_TELEMETRY").then(String::new),
            |name: &str| (name == "ORT_DISABLE_TELEMETRY").then(|| "true".to_string()),
        ] {
            match LocalEmbeddingAdapter::try_new_with_env(config_for(dir.path()), spec, lookup)
                .await
            {
                Err(error @ LocalEmbeddingError::TelemetryNotDisabled { .. }) => {
                    assert!(
                        error.to_string().contains("ORT_DISABLE_TELEMETRY"),
                        "{error}"
                    );
                }
                other => panic!("expected a telemetry refusal, got {:?}", other.err()),
            }
        }
        // With the variable at 1 the telemetry check passes: the refusal that follows is about the
        // runtime library (missing), not about telemetry.
        let error = load_err(spec, dir.path()).await;
        assert!(
            !matches!(error, LocalEmbeddingError::TelemetryNotDisabled { .. }),
            "{error}"
        );
    }

    #[tokio::test]
    async fn refuses_a_missing_weight_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = fixture(dir.path());
        std::fs::remove_file(dir.path().join("tokenizer.json")).expect("remove");
        let error = load_err(spec, dir.path()).await;
        assert!(
            matches!(&error, LocalEmbeddingError::FileMissing { path } if path == "tokenizer.json"),
            "{error}"
        );
        let msg = error.to_string();
        assert!(msg.contains("setup"), "{msg}");
        assert!(msg.contains("downloaded"), "{msg}");
    }

    #[tokio::test]
    async fn an_empty_model_directory_names_the_first_pinned_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let error = LocalEmbeddingAdapter::try_new_with_env(
            config_for(dir.path()),
            &LOCAL_BGE_SMALL_SPEC,
            telemetry_off,
        )
        .await
        .expect_err("an empty directory must be refused");
        assert!(
            matches!(&error, LocalEmbeddingError::FileMissing { path } if path == "onnx/model.onnx"),
            "{error}"
        );
    }

    #[tokio::test]
    async fn refuses_a_flipped_byte() {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = fixture(dir.path());
        let path = dir.path().join("config.json");
        let mut bytes = std::fs::read(&path).expect("read");
        bytes[3] ^= 0x01;
        std::fs::write(&path, &bytes).expect("write");
        let error = load_err(spec, dir.path()).await;
        let pinned = spec
            .files
            .iter()
            .find(|f| f.path == "config.json")
            .expect("pin")
            .sha256;
        match &error {
            LocalEmbeddingError::FileDigest {
                path,
                pinned: pinned_digest,
                actual,
            } => {
                assert_eq!(path, "config.json");
                assert_eq!(pinned_digest, pinned);
                assert_eq!(actual, &sha256_hex(&bytes));
            }
            other => panic!("expected FileDigest, got {other:?}"),
        }
        let msg = error.to_string();
        assert!(msg.contains("config.json"), "{msg}");
        assert!(msg.contains(pinned), "pinned digest named: {msg}");
        assert!(
            msg.contains(&sha256_hex(&bytes)),
            "actual digest named: {msg}"
        );
    }

    #[tokio::test]
    async fn refuses_a_wrong_size() {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = fixture(dir.path());
        let path = dir.path().join("special_tokens_map.json");
        let mut bytes = std::fs::read(&path).expect("read");
        bytes.pop();
        std::fs::write(&path, &bytes).expect("write");
        let error = load_err(spec, dir.path()).await;
        assert!(
            matches!(&error, LocalEmbeddingError::FileSize { path, actual, .. }
                if path == "special_tokens_map.json" && *actual == bytes.len() as u64),
            "{error}"
        );
        assert!(error.to_string().contains("size"), "{error}");
    }

    #[test]
    fn model_file_size_boundaries_name_the_actual_size() {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = fixture(dir.path());
        let pin = spec.files.last().expect("pin");
        let path = dir.path().join(pin.path);
        let original = std::fs::read(&path).expect("read");

        // Exactly the pinned size and digest passes.
        assert!(read_verified(dir.path(), pin).is_ok());

        // One byte long.
        let mut long = original.clone();
        long.push(b'x');
        std::fs::write(&path, &long).expect("write");
        assert!(matches!(read_verified(dir.path(), pin),
                Err(LocalEmbeddingError::FileSize { actual, .. }) if actual == pin.size + 1));

        // One byte short.
        std::fs::write(&path, &original[..original.len() - 1]).expect("write");
        assert!(matches!(read_verified(dir.path(), pin),
                Err(LocalEmbeddingError::FileSize { actual, .. }) if actual == pin.size - 1));

        // Zero bytes.
        std::fs::write(&path, b"").expect("write");
        assert!(matches!(
            read_verified(dir.path(), pin),
            Err(LocalEmbeddingError::FileSize { actual: 0, .. })
        ));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn refuses_a_symlinked_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = fixture(dir.path());
        let real = dir.path().join("tokenizer_config.json.real");
        let link = dir.path().join("tokenizer_config.json");
        std::fs::rename(&link, &real).expect("rename");
        std::os::unix::fs::symlink(&real, &link).expect("symlink");
        let error = load_err(spec, dir.path()).await;
        assert!(
            matches!(&error, LocalEmbeddingError::FileNotRegular { path }
                if path == "tokenizer_config.json"),
            "{error}"
        );
        assert!(error.to_string().contains("symlink"), "{error}");
    }

    #[test]
    fn runtime_library_checks_map_to_their_own_variants() {
        let dir = tempfile::tempdir().expect("tempdir");
        let bytes = b"pretend shared library bytes".to_vec();
        let pin = runtime_pin_of(&bytes);
        let lib = dir.path().join("libonnxruntime.so.0.0.0");

        // Missing (absolute path, no file): the library variant, not FileMissing.
        assert!(matches!(
            verify_runtime_library(&lib, pin),
            Err(LocalEmbeddingError::RuntimeLibraryMissing { .. })
        ));
        // Relative path.
        assert!(matches!(
            verify_runtime_library(Path::new("libonnxruntime.so.0.0.0"), pin),
            Err(LocalEmbeddingError::RuntimePath { .. })
        ));
        // Exact match.
        std::fs::write(&lib, &bytes).expect("write");
        assert!(verify_runtime_library(&lib, pin).is_ok());
        // One byte short, one byte long.
        std::fs::write(&lib, &bytes[..bytes.len() - 1]).expect("write");
        assert!(matches!(
            verify_runtime_library(&lib, pin),
            Err(LocalEmbeddingError::RuntimeLibrarySize { actual, .. })
                if actual == bytes.len() as u64 - 1
        ));
        let mut long = bytes.clone();
        long.push(0);
        std::fs::write(&lib, &long).expect("write");
        assert!(matches!(
            verify_runtime_library(&lib, pin),
            Err(LocalEmbeddingError::RuntimeLibrarySize { actual, .. })
                if actual == bytes.len() as u64 + 1
        ));
        // Right size, one flipped byte.
        let mut flipped = bytes.clone();
        flipped[0] ^= 0x01;
        std::fs::write(&lib, &flipped).expect("write");
        match verify_runtime_library(&lib, pin) {
            Err(LocalEmbeddingError::RuntimeLibraryDigest { pinned, actual, .. }) => {
                assert_eq!(pinned, sha256_hex(&bytes));
                assert_eq!(actual, sha256_hex(&flipped));
            }
            other => panic!("expected RuntimeLibraryDigest, got {other:?}"),
        }
        // A symlinked library is not a regular file.
        #[cfg(unix)]
        {
            let real = dir.path().join("real.so");
            std::fs::write(&real, &bytes).expect("write");
            let link = dir.path().join("link.so");
            std::os::unix::fs::symlink(&real, &link).expect("symlink");
            assert!(matches!(
                verify_runtime_library(&link, pin),
                Err(LocalEmbeddingError::FileNotRegular { .. })
            ));
        }
    }

    /// One value of every variant, in declaration order.
    fn every_variant() -> Vec<(LocalEmbeddingError, bool)> {
        let s = |text: &str| text.to_string();
        vec![
            (
                LocalEmbeddingError::TelemetryNotDisabled { found: s("unset") },
                true,
            ),
            (LocalEmbeddingError::FileMissing { path: s("a") }, true),
            (LocalEmbeddingError::FileNotRegular { path: s("a") }, true),
            (
                LocalEmbeddingError::FileSize {
                    path: s("a"),
                    pinned: 1,
                    actual: 2,
                },
                true,
            ),
            (
                LocalEmbeddingError::FileDigest {
                    path: s("a"),
                    pinned: s("p"),
                    actual: s("q"),
                },
                true,
            ),
            (
                LocalEmbeddingError::FileUnreadable {
                    path: s("a"),
                    reason: s("denied"),
                },
                true,
            ),
            (
                LocalEmbeddingError::RuntimeLibraryMissing { path: s("l") },
                true,
            ),
            (
                LocalEmbeddingError::RuntimeLibrarySize {
                    path: s("l"),
                    pinned: 1,
                    actual: 2,
                    artifact: s("onnxruntime-linux-x64-0.0.0.tgz"),
                },
                true,
            ),
            (
                LocalEmbeddingError::RuntimeLibraryDigest {
                    path: s("l"),
                    pinned: s("p"),
                    actual: s("q"),
                    artifact: s("onnxruntime-linux-x64-0.0.0.tgz"),
                },
                true,
            ),
            (
                LocalEmbeddingError::PlatformUnsupported {
                    os: s("macos"),
                    arch: s("aarch64"),
                },
                true,
            ),
            (
                LocalEmbeddingError::RuntimePath {
                    path: s("l"),
                    reason: s("relative"),
                },
                true,
            ),
            (
                LocalEmbeddingError::RuntimeLoad {
                    path: s("l"),
                    reason: s("dlopen"),
                },
                true,
            ),
            (LocalEmbeddingError::ModelLoad(s("bad graph")), true),
            (LocalEmbeddingError::Inference(s("shape")), false),
            (LocalEmbeddingError::Worker(s("poisoned")), false),
        ]
    }

    #[test]
    fn every_setup_variant_is_permanent_and_never_transient_on_the_port() {
        for (error, permanent) in every_variant() {
            assert_eq!(error.is_permanent(), permanent, "{error:?}");
            let text = error.to_string();
            match EmbeddingError::from(error) {
                EmbeddingError::ProviderError(message) => assert_eq!(message, text),
                other => panic!("expected ProviderError, got {other:?}"),
            }
        }
    }

    #[test]
    fn runtime_pin_is_the_github_release_library() {
        let pin = &LOCAL_BGE_SMALL_SPEC.runtime;
        assert_eq!(pin.version, "1.31.0");
        assert_eq!(pin.file, "libonnxruntime.so.1.31.0");
        assert_eq!(pin.size, 29_345_384);
        assert_eq!(
            pin.sha256,
            "469849977cb60744ea160927e1a3a0643fd4c55c0aff743251c6d293402e334e"
        );
        assert_eq!(runtime_artifact(pin), "onnxruntime-linux-x64-1.31.0.tgz");
    }

    #[test]
    fn platform_scope_is_linux_x86_64_only() {
        assert!(check_platform("linux", "x86_64").is_ok());
        for (os, arch) in [
            ("linux", "aarch64"),
            ("macos", "aarch64"),
            ("macos", "x86_64"),
            ("windows", "x86_64"),
        ] {
            let error = check_platform(os, arch).expect_err("must be refused");
            assert!(error.is_permanent());
            match &error {
                LocalEmbeddingError::PlatformUnsupported {
                    os: found_os,
                    arch: found_arch,
                } => {
                    assert_eq!((found_os.as_str(), found_arch.as_str()), (os, arch));
                }
                other => panic!("expected PlatformUnsupported, got {other:?}"),
            }
            let text = error.to_string();
            assert!(text.contains("Linux x86_64"), "{text}");
            assert!(text.contains(os) && text.contains(arch), "{text}");
        }
    }

    #[test]
    fn platform_check_sits_after_the_files_and_before_the_library() {
        // Files come before the platform: a missing file wins on a foreign host.
        let empty = tempfile::tempdir().expect("tempdir");
        let spec = fixture(empty.path());
        std::fs::remove_file(empty.path().join("config.json")).expect("remove");
        let config = config_for(empty.path());
        assert!(matches!(
            load_backend_for_host(&config, spec, "macos", "aarch64").err(),
            Some(LocalEmbeddingError::FileMissing { .. })
        ));

        // A complete fixture on a foreign host: the platform wins over the library.
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = fixture(dir.path());
        let config = config_for(dir.path());
        assert!(matches!(
            load_backend_for_host(&config, spec, "macos", "aarch64").err(),
            Some(LocalEmbeddingError::PlatformUnsupported { .. })
        ));

        // A complete fixture on Linux x86_64 reaches the library check.
        assert!(matches!(
            load_backend_for_host(&config, spec, "linux", "x86_64").err(),
            Some(LocalEmbeddingError::RuntimeLibraryMissing { .. })
        ));
    }

    #[test]
    fn runtime_refusals_name_the_artifact_and_the_scope() {
        let dir = tempfile::tempdir().expect("tempdir");
        let bytes = b"pretend shared library bytes".to_vec();
        let pin = runtime_pin_of(&bytes);
        let lib = dir.path().join("libonnxruntime.so.0.0.0");

        std::fs::write(&lib, &bytes[..bytes.len() - 1]).expect("write");
        let size = verify_runtime_library(&lib, pin).expect_err("size");
        let mut flipped = bytes.clone();
        flipped[0] ^= 0x01;
        std::fs::write(&lib, &flipped).expect("write");
        let digest = verify_runtime_library(&lib, pin).expect_err("digest");
        for error in [size, digest] {
            let text = error.to_string();
            assert!(text.contains("onnxruntime-linux-x64-0.0.0.tgz"), "{text}");
            assert!(text.contains("Linux x86_64"), "{text}");
        }
        let missing = verify_runtime_library(&dir.path().join("absent.so"), pin)
            .expect_err("missing")
            .to_string();
        assert!(missing.contains("Linux x86_64"), "{missing}");
        assert!(
            missing.contains("nothing is downloaded at run time"),
            "{missing}"
        );
    }

    #[test]
    fn the_module_has_no_conditional_compilation_on_the_host() {
        let whole = include_str!("embedding.rs");
        let production = whole
            .split("\n#[cfg(test)]\nmod tests")
            .next()
            .expect("production text");
        let needle = concat!("target", "_os");
        assert!(!production.contains(needle));
    }

    fn production_text() -> &'static str {
        include_str!("embedding.rs")
            .split("\n#[cfg(test)]\nmod tests")
            .next()
            .expect("production text")
    }

    #[test]
    fn telemetry_guard_is_cited_and_unconditional() {
        let text = LocalEmbeddingError::TelemetryNotDisabled {
            found: "unset".to_string(),
        }
        .to_string();
        for needle in ["Privacy.md", "telemetry_environment.h", "v1.31.0"] {
            assert!(text.contains(needle), "{needle} in {text}");
        }
        let lookup = |value: &'static str| {
            move |name: &str| (name == "ORT_DISABLE_TELEMETRY").then(|| value.to_string())
        };
        assert!(check_telemetry_disabled(&lookup("1")).is_ok());
        for refused in [" 1", "yes", "true", "0", ""] {
            assert!(
                matches!(
                    check_telemetry_disabled(&lookup(refused)),
                    Err(LocalEmbeddingError::TelemetryNotDisabled { .. })
                ),
                "{refused:?}"
            );
        }
        // The guard function holds no host lookup and no conditional compilation, and the API
        // switch is still called as the second, partial switch.
        let production = production_text();
        let start = production
            .find(concat!("fn check_telemetry", "_disabled("))
            .expect("guard");
        let guard = &production[start..];
        let end = guard.find("\n}\n").expect("guard end");
        let guard = &guard[..end];
        for needle in [
            concat!("cf", "g!"),
            concat!("cf", "g("),
            concat!("consts", "::OS"),
            concat!("target", "_os"),
            concat!("env", "::consts"),
        ] {
            assert!(!guard.contains(needle), "{needle}");
        }
        assert!(production.contains("with_telemetry(false)"));
        assert!(production.contains("Privacy.md"));
    }

    #[tokio::test]
    async fn setup_faults_report_in_documented_order() {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = fixture(dir.path());
        std::fs::remove_file(dir.path().join("tokenizer.json")).expect("remove");
        let config_path = dir.path().join("config.json");
        let mut bytes = std::fs::read(&config_path).expect("read");
        bytes[0] ^= 0x01;
        std::fs::write(&config_path, &bytes).expect("write");

        // Telemetry first, ahead of the missing and altered files.
        let none = |_: &str| None;
        assert!(matches!(
            LocalEmbeddingAdapter::try_new_with_env(config_for(dir.path()), spec, none)
                .await
                .err(),
            Some(LocalEmbeddingError::TelemetryNotDisabled { .. })
        ));
        // Then the model files in spec order: tokenizer.json precedes the altered config.json.
        assert!(matches!(
            load_err(spec, dir.path()).await,
            LocalEmbeddingError::FileMissing { path } if path == "tokenizer.json"
        ));
        // Restore the files; with two faults left (foreign host, missing library) the platform wins.
        let clean = tempfile::tempdir().expect("tempdir");
        let clean_spec = fixture(clean.path());
        let config = config_for(clean.path());
        assert!(matches!(
            load_backend_for_host(&config, clean_spec, "windows", "x86_64").err(),
            Some(LocalEmbeddingError::PlatformUnsupported { .. })
        ));
        // Library order: relative path, then size, then digest.
        let bytes = b"pretend shared library bytes".to_vec();
        let pin = runtime_pin_of(&bytes);
        let lib = clean.path().join("libonnxruntime.so.0.0.0");
        let mut wrong = bytes.clone();
        wrong[0] ^= 0x01;
        wrong.push(0);
        std::fs::write(&lib, &wrong).expect("write");
        assert!(matches!(
            verify_runtime_library(&lib, pin),
            Err(LocalEmbeddingError::RuntimeLibrarySize { .. })
        ));
        assert!(matches!(
            verify_runtime_library(Path::new("relative.so"), pin),
            Err(LocalEmbeddingError::RuntimePath { .. })
        ));
    }

    #[test]
    fn runtime_claim_first_path_wins() {
        let slot = Mutex::new(None);
        let a = Path::new("/opt/a/libonnxruntime.so");
        let b = Path::new("/opt/b/libonnxruntime.so");
        assert!(claim_runtime(&slot, a, || Ok(())).is_ok());
        assert_eq!(slot.lock().expect("lock").as_deref(), Some(a));

        let mut called = false;
        let refused = claim_runtime(&slot, b, || {
            called = true;
            Ok(())
        });
        assert!(matches!(
            refused,
            Err(LocalEmbeddingError::RuntimePath { ref path, .. }) if path == "/opt/b/libonnxruntime.so"
        ));
        assert!(!called, "the loader must not run for the losing path");
        assert_eq!(slot.lock().expect("lock").as_deref(), Some(a));
        // The same path claims again without conflict.
        assert!(claim_runtime(&slot, a, || Ok(())).is_ok());
    }

    #[test]
    fn runtime_claim_failed_load_claims_nothing() {
        let slot = Mutex::new(None);
        let a = Path::new("/opt/a/libonnxruntime.so");
        let b = Path::new("/opt/b/libonnxruntime.so");
        let failed = claim_runtime(&slot, a, || {
            Err(LocalEmbeddingError::RuntimeLoad {
                path: "/opt/a/libonnxruntime.so".to_string(),
                reason: "dlopen failed".to_string(),
            })
        });
        assert!(matches!(
            failed,
            Err(LocalEmbeddingError::RuntimeLoad { .. })
        ));
        assert!(slot.lock().expect("lock").is_none());
        assert!(claim_runtime(&slot, b, || Ok(())).is_ok());
        assert_eq!(slot.lock().expect("lock").as_deref(), Some(b));
    }

    #[test]
    fn runtime_claim_holds_under_a_race() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let slot = Arc::new(Mutex::new(None));
        let loads = Arc::new(AtomicUsize::new(0));
        let paths = [
            PathBuf::from("/opt/a/libonnxruntime.so"),
            PathBuf::from("/opt/b/libonnxruntime.so"),
        ];
        let barrier = Arc::new(std::sync::Barrier::new(8));
        let handles: Vec<_> = (0..8)
            .map(|index| {
                let slot = Arc::clone(&slot);
                let loads = Arc::clone(&loads);
                let barrier = Arc::clone(&barrier);
                let path = paths[index % 2].clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    let result = claim_runtime(&slot, &path, || {
                        loads.fetch_add(1, Ordering::SeqCst);
                        std::thread::sleep(std::time::Duration::from_millis(5));
                        Ok(())
                    });
                    (path, result)
                })
            })
            .collect();
        let outcomes: Vec<_> = handles
            .into_iter()
            .map(|handle| handle.join().expect("thread"))
            .collect();
        let winner = slot
            .lock()
            .expect("lock")
            .clone()
            .expect("exactly one path recorded");
        for (path, result) in &outcomes {
            if *path == winner {
                assert!(result.is_ok(), "{path:?}: {result:?}");
            } else {
                assert!(
                    matches!(result, Err(LocalEmbeddingError::RuntimePath { .. })),
                    "{path:?}: {result:?}"
                );
            }
        }
        // Only the winning path ever reached the loader (four racers named it).
        assert_eq!(loads.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn never_reads_ort_dylib_path() {
        let whole = include_str!("embedding.rs");
        let production = whole
            .split("\n#[cfg(test)]\nmod tests")
            .next()
            .expect("production text");
        let variable = concat!("ORT_DYLIB", "_PATH");
        assert!(!production.contains(variable));
        assert!(production.contains("init_from("));
    }
}
