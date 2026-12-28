// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Vial {1}
//! Artifact
//!
//! At the beginning of your upkeep, you may put a charge counter on this artifact.
//! {T}: You may put a creature card with mana value equal to the number of charge counters on this
//! artifact from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherVial
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Charge, 1))),
        Ability::activated(Cost::TAP).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::stat(
                            Stat::ManaValue,
                            Comparison::Equal,
                            StatValue::Amount(&Amount::Counters(
                                Objects::This,
                                CounterKind::Charge,
                            )),
                        ),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
