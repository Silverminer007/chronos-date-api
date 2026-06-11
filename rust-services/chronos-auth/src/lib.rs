pub mod claims;
pub mod validator;
pub mod jwks;

#[cfg(feature = "axum-extractor")]
pub mod extractors;

// Convenience Re-exports
pub use claims::Claims;
pub use validator::{AuthError, JwtValidator};
pub use jwks::JwksCache;

#[cfg(feature = "axum-extractor")]
pub use extractors::axum::AuthenticatedUser;
