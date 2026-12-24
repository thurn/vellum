// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Aspirant {1}{R}
//! Creature — Satyr Berserker, 1/1
//!
//! Whenever you sacrifice a permanent, put a +1/+1 counter on this creature.
//! {1}{R}, {T}, Sacrifice a creature or enchantment: This creature deals 1 damage to target
//! creature. That creature can't block this turn.
// End of the generated card header.
// Provisional (unread 72da37bbf4b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodAspirant
    .abilities(&[
        Ability::triggered(
            &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Any)) },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ])),
            ],
        ))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
