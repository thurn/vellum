//! How much damage a redirection effect of a resolved spell or ability redirects.

#[cfg(doc)]
use super::Rewrite;
use crate::Amount;

/// How much damage a [`Rewrite::RedirectNext`] redirects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RedirectedAmount {
    Fixed(u8),
    /// "The next X damage": the amount as the spell or ability resolves (see CR 608.2h).
    Of(&'static Amount),
}
