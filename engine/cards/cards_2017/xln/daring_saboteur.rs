// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Saboteur {1}{U}
//! Creature — Human Pirate, 2/1
//!
//! {2}{U}: This creature can't be blocked this turn.
//! Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard
//! a card.
// End of the generated card header.
// Phase draft faf6c287a8a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringSaboteur
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
    ])
    .card();
