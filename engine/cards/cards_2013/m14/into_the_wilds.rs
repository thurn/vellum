// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Wilds {3}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, look at the top card of your library. If it's a land card, you
//! may put it onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoTheWilds
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            look_at(you(), top_of_library(&you(), 1)),
            if_then(
                Condition::Is(top_of_library(&you(), 1), Filter::Types(Types::LAND)),
                &may(
                    you(),
                    &put_onto_battlefield(&PutOnto {
                        objects: top_of_library(&you(), 1),
                        under: None,
                        tapped: false,
                        linked: false,
                        attacking: None,
                        counters: &[],
                        changed: &[],
                        attacking_if: None,
                        counters_if: None,
                    }),
                ),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
