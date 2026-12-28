// Generated from the card store by `just card header`: notes go below the end marker.
//! Federation Resupply {1}{W}
//! Sorcery
//!
//! Search your library for an Aura, Equipment, or Spacecraft card, reveal it, put it into your
//! hand, then shuffle.
//! Beam me up {3}{W} (You may cast this card from your graveyard for {3}{W} if you also return a
//! creature you control to its owner's hand. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FederationResupply
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Aura),
            Filter::Subtype(Subtype::Equipment),
            Filter::Subtype(Subtype::Spacecraft),
        ]),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::beam_me_up(mana("{3}{W}"))])
    .card();
