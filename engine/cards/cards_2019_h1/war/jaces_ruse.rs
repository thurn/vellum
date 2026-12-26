// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Ruse {3}{U}{U}
//! Sorcery
//!
//! Return up to two target creatures to their owner's hand. You may search your library and/or
//! graveyard for a card named Jace, Arcane Strategist, reveal it, and put it into your hand. If you
//! search your library this way, shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacesRuse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            return_to_hand(target()),
            may(
                you(),
                &Effect::SearchZones {
                    searcher: you(),
                    owner: &Players::You,
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Jace, Arcane Strategist"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .card();
