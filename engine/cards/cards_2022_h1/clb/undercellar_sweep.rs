// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercellar Sweep {4}{W}
//! Enchantment
//!
//! When this enchantment enters, you take the initiative.
//! Whenever you attack, if you or a player you're attacking has the initiative, you create two 1/1
//! white Soldier creature tokens that are tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierToken.card();

/// "If you or a player you're attacking has the initiative."
const INITIATIVE_IN_REACH: Condition = Condition::Any(&[
    Condition::Holds(Players::You, PlayerDesignation::Initiative),
    Condition::AttackingDesignation(PlayerDesignation::Initiative),
]);

pub static CARD: CardDef = Printed::UndercellarSweep
    .abilities(&[
        when_enters(&take_initiative(you())),
        Ability::triggered(&Trigger::attack(Players::You))
            .only_if(&INITIATIVE_IN_REACH)
            .effect(&create_tokens_arriving(
                you(),
                &SOLDIER,
                Amount::Fixed(2),
                Arrival::attacking(Players::EachOpponent),
            )),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
        &SOLDIER,
    ]);
