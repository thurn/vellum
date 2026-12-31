//! What a player is asked about the cards they drafted before the opening hands are drawn.
//! Implements: none. Holds the question that the rules crate asks (see CR 103.3).

#[cfg(doc)]
use super::Pending;

/// Which question [`Pending::ExileBeforeShuffle`] asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BeforeShuffle {
    /// Whether to reveal one of the `copies` of the card not yet asked about.
    Reveal { copies: u8 },
    /// Which cards to exile for the copy revealed. `picked` has a bit for each place in the
    /// player's sideboard list chosen so far, and `copies` are still to be asked about.
    Exile { copies: u8, picked: u16 },
}
