// Generated from the card store by `just card header`: notes go below the end marker.
//! Autumn Willow {4}{G}{G}
//! Legendary Creature — Avatar, 4/4
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! {G}: Until end of turn, Autumn Willow can be the target of spells and abilities controlled by
//! target player as though it didn't have shroud.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AutumnWillow
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}")))
        .target(&TargetSpec::player())
        .effect(&change_rule(
            &RuleChange {
                players: target_player(),
                what: Governed::IgnoreShroud(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
