// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Arcavios {3}{U}{U}
//! Battle — Siege, defense 7
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, search your library, graveyard, and/or outside the game for an instant
//! or sorcery card you own, reveal it, and put it into your hand. If you search your library this
//! way, shuffle.
//!
//! Invocation of the Founders
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell from your hand, you may copy that spell. You may
//! choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfArcavios,
    PrintedShape::InvasionOfArcavios,
    &[
        Printed::InvasionOfArcavios.abilities(&[
            Ability::siege(),
            when_enters(&Effect::Bring(Bring::SearchZonesOrOutside {
                filter: Filter::AnyOf(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Types(Types::SORCERY),
                ]),
            })),
        ]),
        Printed::InvocationOfTheFounders.abilities(&[Ability::triggered(
            &const {
                Trigger::casts_from(
                    Players::You,
                    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                    Zone::Hand,
                )
            },
        )
        .effect(&may(you(), &copy_spell(that_card())))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
