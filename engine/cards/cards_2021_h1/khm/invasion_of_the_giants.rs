// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of the Giants {U}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Scry 2.
//! II — Draw a card. Then you may reveal a Giant card from your hand. When you do, this Saga deals
//! 2 damage to target opponent or planeswalker.
//! III — The next Giant spell you cast this turn costs {2} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GIANT: Filter = Filter::Subtype(Subtype::Giant);

pub static CARD: CardDef = Printed::InvasionOfTheGiants
    .abilities(&[
        Ability::chapter(1).effect(&scry(you(), 2)),
        Ability::chapter(2).effect(&sequence(&[
            draw(you(), 1),
            may_choose(
                you(),
                cards_in(Zone::Hand, &Players::You, GIANT),
                Prompt::new(Purpose::Choose).most(1),
            ),
            reveal(those()),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(2)),
        Ability::chapter(3).effect(&change_rule(
            &RuleChange::spell_costs(
                Players::You,
                GIANT,
                SpellCost::NextLessBy(&Amount::Fixed(2)),
            ),
            Duration::EndOfTurn,
        )),
    ])
    .card();
