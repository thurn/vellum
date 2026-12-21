// Generated from the card store by `just card header`: notes go below the end marker.
//! Drownyard Amalgam {4}{U}
//! Creature — Zombie Horror, 3/6
//!
//! When this creature enters, target player mills three cards. (They put the top three cards of
//! their library into their graveyard.)
//! {2}{U}: This creature can't be blocked this turn.
// End of the generated card header.
// Phase draft 23dc0c11fbc4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownyardAmalgam
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 3)),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
