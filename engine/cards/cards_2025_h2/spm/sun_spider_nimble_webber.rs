// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun-Spider, Nimble Webber {3}{W/U}
//! Legendary Creature — Spider Human Hero, 3/2
//!
//! During your turn, Sun-Spider has flying.
//! When Sun-Spider enters, search your library for an Aura or Equipment card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunSpiderNimbleWebber
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(you())),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        when_enters(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
            ]),
            Found::RevealToHand,
        )),
    ])
    .card();
