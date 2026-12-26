// Generated from the card store by `just card header`: notes go below the end marker.
//! Devouring Tendrils {1}{G}
//! Sorcery
//!
//! Target creature you control deals damage equal to its power to target creature or planeswalker
//! you don't control. When the permanent you don't control dies this turn, you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BITTEN: Types = Types::CREATURE.union(Types::PLANESWALKER);

pub static CARD: CardDef = Printed::DevouringTendrils
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                    Filter::Not(&yours()),
                ])),
            ])
            .effect(&sequence(&[
                damage_from(
                    target(),
                    &Recipients::Permanents(nth_target(1)),
                    Amount::Power(target()),
                ),
                delay_with(1, nth_target(1)),
            ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(BITTEN)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&gain_life(you(), 2)),
    ])
    .card();
