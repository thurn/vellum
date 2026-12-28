// Generated from the card store by `just card header`: notes go below the end marker.
//! Armor Wars {2}{U}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You may draw a card for each artifact you control. If you do, each opponent draws a card.
//! II — Artifact spells you cast this turn cost {1} less to cast.
//! III — This Saga deals X damage to target opponent, where X is the greatest mana value among
//! artifacts you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmorWars
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            may(
                you(),
                &Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ),
            if_then(Condition::Did, &draw(each_opponent(), 1)),
        ])),
        Ability::chapter(2).effect(&change_rule(
            &RuleChange::spell_costs(
                Players::You,
                Filter::Types(Types::ARTIFACT),
                SpellCost::Less(1),
            ),
            Duration::EndOfTurn,
        )),
        Ability::chapter(3)
            .where_x()
            .target(&TargetSpec::opponent())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Greatest(
                    Stat::ManaValue,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            }),
    ])
    .card();
