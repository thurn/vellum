//! Reads and writes JSON through text alone.
//!
//! `serde_json` compiles the whole reader of a type again for each kind of source (text, bytes,
//! a stream, a [`Value`]), and its whole writer again for each kind of output. A save holds
//! hundreds of types, so this crate turns every other form into text first.

use serde::Serialize;
use serde::de::{DeserializeOwned, Error as _};
use serde_json::{Error, Value};

/// The value `bytes` hold.
pub(crate) fn from_bytes<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Error> {
    serde_json::from_str(std::str::from_utf8(bytes).map_err(Error::custom)?)
}

/// `value` read as a `T`.
pub(crate) fn from_value<T: DeserializeOwned>(value: &Value) -> Result<T, Error> {
    serde_json::from_str(&value.to_string())
}

/// `value` as a JSON tree.
pub(crate) fn to_value(value: &impl Serialize) -> Result<Value, Error> {
    serde_json::from_str(&serde_json::to_string(value)?)
}
