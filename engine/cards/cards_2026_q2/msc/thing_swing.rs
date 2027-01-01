// Generated from the card store by `just card header`: notes go below the end marker.
//! Thing Swing {3}{G}
//! Instant
//!
//! This spell costs {2} less to cast if it targets a Hero you control.
//! Target creature you control deals damage equal to twice its power to target creature an opponent
//! controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThingSwing
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Hero),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ])
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Times(2, &Amount::Power(target())),
            })),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
