// Generated from the card store by `just card header`: notes go below the end marker.
//! The Night of the Doctor {4}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after II.)
//! I — Destroy all creatures.
//! II — Return target legendary creature card from your graveyard to the battlefield. Put your
//! choice of a first strike, vigilance, or lifelink counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CounterKind;

pub static CARD: CardDef = Printed::TheNightOfTheDoctor
    .abilities(&[
        Ability::chapter(1).effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                add_counter_of_choice(
                    those(),
                    &[
                        CounterKind::FirstStrike,
                        CounterKind::Vigilance,
                        CounterKind::Lifelink,
                    ],
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
