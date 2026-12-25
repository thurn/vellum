//! A spell a replacement effect puts on the bottom of its owner's library rather than into a
//! graveyard: "If that spell would be put into a graveyard, put it on the bottom of its owner's
//! library instead" ([`vellum_card::CastTerms::bottomed_instead`]).
//!
//! Implements: none. Says where in its library a moved object goes.

use crate::bitboard::Bitboard;
use crate::ids::SlotId;
use crate::zone::Place;

/// Where the object in `slot` goes in the zone it moves to: the bottom where it is one of
/// `bottomed`, and else `place`, the batch's. One test of an option in every other batch.
#[inline]
pub(super) fn place_of<S: SlotId>(bottomed: Option<&Bitboard<S>>, slot: S, place: Place) -> Place {
    match bottomed {
        Some(bottomed) if bottomed.contains(slot) => Place::Bottom,
        _ => place,
    }
}
