// Generated from the card store by `just card header`: notes go below the end marker.
//! Ant-Man, Reformed Rogue {2}{G/U}
//! Legendary Creature — Human Rogue Hero, 2/3
//!
//! Whenever you cast a green spell, Ant-Man gets +1/+0 and gains trample until end of turn.
//! Whenever you cast a blue spell, Ant-Man gets -1/-0 until end of turn and can't be blocked this
//! turn.
//! Whenever Ant-Man deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread ccd38125ad00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AntManReformedRogue
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::GREEN))).effect(
            &modify(
                this(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
        ),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE))).effect(
            &sequence(&[
                modify(
                    this(),
                    &[Modification::ModifyPt(-1, 0)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(this()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ]),
        ),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
