// Generated from the card store by `just card header`: notes go below the end marker.
//! Scalpelexis {4}{U}
//! Creature — Beast, 1/5
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever this creature deals combat damage to a player, that player exiles the top four cards of
//! their library. If two or more of those cards have the same name, repeat this process.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_FOUR: Effect = exile(top_of_library(&that_player(), 4));

static SHARE_A_NAME: Condition = Condition::ShareNameAtLeast {
    among: &those(),
    count: 2,
};

pub static CARD: CardDef = Printed::Scalpelexis
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&repeat_while(
            you(),
            &EXILE_FOUR,
            &SHARE_A_NAME,
        )),
    ])
    .card();
