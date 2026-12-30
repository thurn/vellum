use std::fmt;

/// Why an operation behind one of these traits failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The hub or the git remote cannot be reached.
    Unreachable(String),
    /// A rebase conflict, a lost claim or a failed precondition.
    Conflict(String),
    /// The named thing does not exist.
    NotFound(String),
    /// The request was malformed or the configuration is wrong.
    Invalid(String),
    /// A local file or process failed.
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unreachable(m) => write!(f, "unreachable: {m}"),
            Error::Conflict(m) => write!(f, "conflict: {m}"),
            Error::NotFound(m) => write!(f, "not found: {m}"),
            Error::Invalid(m) => write!(f, "invalid: {m}"),
            Error::Io(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {}

/// Begins the message of an [`Error::Unreachable`] whose cause is that the remote refused this
/// account, which no retry repairs.
pub const ACCESS_REFUSED: &str = "access to the remote was refused";

/// What Git, or an agent quoting it, says when the remote refuses the account.
const REFUSED: &[&str] = &[
    "authentication failed",
    "authentication required",
    "required authentication",
    "requires authentication",
    "could not read username",
    "could not read password",
    "terminal prompts disabled",
    "permission denied (publickey",
    "repository not found",
    "access denied",
    "connect tunnel failed, response 403",
    "returned error: 401",
    "returned error: 403",
    "returned error: 407",
];

const TRANSPORT_FAILED: &str = "a transient Git transport error";

/// What the same says when the network failed, which may work on the next try.
const TRANSIENT: &[&str] = &[
    "could not resolve host",
    "connection timed out",
    "operation timed out",
    "connection reset",
    "failed to connect",
    "network is unreachable",
    "remote end hung up unexpectedly",
    "connection refused",
    "early eof",
    "returned error: 5",
];

/// What the same says when there is no local checkout to read from.
const NO_SOURCE: &[&str] = &["no verified local source", "not a git repository"];

fn says(text: &str, phrases: &[&str]) -> bool {
    let text = text.to_ascii_lowercase();
    phrases.iter().any(|phrase| text.contains(phrase))
}

/// Whether `text` says that the remote refused this account.
pub fn is_access_refusal(text: &str) -> bool {
    says(text, REFUSED)
}

/// Which kind of source failure `text` reports, in words for a diagnostic, if it reports one.
pub fn source_fault(text: &str) -> Option<&'static str> {
    if is_access_refusal(text) {
        Some("the account's access to the remote was refused, so an operator must restore it")
    } else if says(text, NO_SOURCE) {
        Some("local source is missing")
    } else if says(text, TRANSIENT) {
        Some("a network error, which may clear on a retry")
    } else {
        None
    }
}

impl Error {
    /// A failed Git fetch, marked when Git reports an account refusal or a transport error.
    pub fn remote_fetch(stderr: &str, message: String) -> Self {
        if is_access_refusal(stderr) {
            Self::Unreachable(format!("{ACCESS_REFUSED}: {message}"))
        } else if says(stderr, TRANSIENT) {
            Self::Unreachable(format!("{TRANSPORT_FAILED}: {message}"))
        } else {
            Self::Unreachable(message)
        }
    }

    /// Whether a Git fetch failed with a transport error that may clear on retry.
    pub fn transient_transport(&self) -> bool {
        matches!(self, Error::Unreachable(message) if message.starts_with(TRANSPORT_FAILED))
    }

    /// Whether this is a remote that refused the account (see [`ACCESS_REFUSED`]).
    pub fn access_refused(&self) -> bool {
        matches!(self, Error::Unreachable(message) if message.starts_with(ACCESS_REFUSED))
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Error::Io(error.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
