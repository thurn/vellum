// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmal Mount {1}{U}
//! Creature — Illusion Horse, 1/1
//!
//! Flying
//! {T}: Target creature you control with toughness 2 or less gets +1/+1 and gains flying until end
//! of turn. When this creature leaves the battlefield this turn, sacrifice that creature. When the
//! creature leaves the battlefield this turn, sacrifice this creature.
// End of the generated card header.

use crate::prelude::*;

/// "Creature you control with toughness 2 or less".
const SMALL: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(Stat::Toughness, Comparison::AtMost, StatValue::Number(2)),
    yours(),
]);

pub static CARD: CardDef = Printed::PhantasmalMount
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(SMALL))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::EndOfTurn,
                ),
                // When the Mount leaves, the creature; when the creature leaves, the Mount.
                delay_with(1, target()),
                delay_with(2, target()),
            ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Leaves,
                    vellum_card::Subject::This,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&sacrifice(carried_object())),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Leaves,
                    vellum_card::Subject::Carried(Filter::Any),
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&sacrifice(this())),
    ])
    .card();
