// Generated from the card store by `just card header`: notes go below the end marker.
//! Intimidator Initiate {R}
//! Creature — Goblin Shaman, 1/1
//!
//! Whenever a player casts a red spell, you may pay {1}. If you do, target creature can't block
//! this turn.
// End of the generated card header.
// Provisional (unread 9c2365502b20, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntimidatorInitiate
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Colors(Colors::RED)))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(
                    if_you_do(),
                    &change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::Block(target()),
                            when: When::Never,
                        },
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
