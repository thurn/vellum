// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitter Downfall {3}{B}
//! Instant
//!
//! This spell costs {3} less to cast if it targets a creature that was dealt damage this turn.
//! Destroy target creature. Its controller loses 2 life.
// End of the generated card header.
// Provisional (unread 2ee9e74d4999, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitterDownfall
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::DealtDamageThisTurn,
                    ]),
                }),
                only: false,
            },
            SpellCost::Less(3),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                lose_life(controller_of(target()), 2),
            ])),
    ])
    .card();
