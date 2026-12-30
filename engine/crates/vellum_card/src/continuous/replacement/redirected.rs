//! How much damage a redirection takes ([`super::Rewrite::RedirectNext`]).

use crate::Amount;

/// How much damage a [`super::Rewrite::RedirectNext`] redirects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RedirectedAmount {
    Fixed(u8),
    /// "The next X damage": the amount as the spell or ability resolves (see CR 608.2h).
    Of(&'static Amount),
}
