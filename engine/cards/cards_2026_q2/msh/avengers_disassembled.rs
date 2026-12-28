// Generated from the card store by `just card header`: notes go below the end marker.
//! Avengers Disassembled {1}{R}{R}
//! Sorcery
//!
//! Choose one or both —
//! • Avengers Disassembled deals 3 damage to each creature.
//! • Destroy target land. Its controller may search their library for a basic land card, put it
//! onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);
pub static CARD: CardDef = Printed::AvengersDisassembled
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents(creature())),
                    amount: Amount::Fixed(3),
                },
                &[],
            ),
            Mode::new(
                &sequence(&[
                    destroy(target()),
                    may(
                        controller_of(target()),
                        &search(
                            controller_of(target()),
                            BASIC_LAND,
                            Found::OntoBattlefieldTapped,
                        ),
                    ),
                ]),
                &[TargetSpec::permanent(land())],
            ),
        ],
    ))])
    .card();
