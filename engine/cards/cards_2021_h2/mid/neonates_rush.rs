// Generated from the card store by `just card header`: notes go below the end marker.
//! Neonate's Rush {2}{R}
//! Instant
//!
//! This spell costs {1} less to cast if you control a Vampire.
//! Neonate's Rush deals 1 damage to target creature and 1 damage to its controller. Draw a card.
// End of the generated card header.
// Provisional (unread 2ad7ea60c513, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeonatesRush
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
                deal_damage_to(controller_of(target()), 1),
                draw(you(), 1),
            ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And, Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card();
