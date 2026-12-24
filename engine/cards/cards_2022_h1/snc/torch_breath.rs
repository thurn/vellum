// Generated from the card store by `just card header`: notes go below the end marker.
//! Torch Breath {X}{R}
//! Instant
//!
//! This spell costs {2} less to cast if it targets a blue permanent.
//! This spell can't be countered.
//! Torch Breath deals X damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (unread 18c6b3d75df1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorchBreath
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Colors(Colors::BLUE),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            }),
    ])
    .card();
