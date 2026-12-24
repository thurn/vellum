// Generated from the card store by `just card header`: notes go below the end marker.
//! Drownyard Amalgam {4}{U}
//! Creature — Zombie Horror, 3/6
//!
//! When this creature enters, target player mills three cards. (They put the top three cards of
//! their library into their graveyard.)
//! {2}{U}: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 23dc0c11fbc4, rulings, ui): `just set debt` says what is left to settle.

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
