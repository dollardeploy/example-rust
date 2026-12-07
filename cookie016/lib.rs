//! Re-exports cookie 0.18.3 under the API spelling that actix-http's
//! `cookie ^0.16` requirement resolves to. This exists only so that no
//! affected cookie 0.16 is used (RUSTSEC-2026-0594).

pub use cookie::*;
