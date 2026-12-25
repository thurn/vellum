// Generated from the card store by `just card header`: notes go below the end marker.
//! Knockout Blow {2}{W}
//! Instant
//!
//! This spell costs {2} less to cast if it targets a red creature.
//! Knockout Blow deals 4 damage to target attacking or blocking creature and you gain 2 life.
// End of the generated card header.
// Provisional (unread b18764293208, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnockoutBlow
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::RED),
                    ]),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(4),
                },
                gain_life(you(), 2),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
