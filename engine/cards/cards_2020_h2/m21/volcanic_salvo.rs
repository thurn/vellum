// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Salvo {10}{R}{R}
//! Sorcery
//!
//! This spell costs {X} less to cast, where X is the total power of creatures you control.
//! Volcanic Salvo deals 6 damage to each of up to two target creatures and/or planeswalkers.
// End of the generated card header.
// Provisional (unread 5c6ee52030a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicSalvo
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
        ))
        .on_the_stack()
        .where_x(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            }),
    ])
    .card();
