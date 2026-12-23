// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Administrator {3}{B}{R}
//! Creature — Human Soldier, 5/4
//!
//! Raid — This creature enters with a +1/+1 counter on it if you attacked this turn.
//! Whenever this creature attacks, create a 2/2 red Soldier creature token with firebending 1.
//! (Whenever it attacks, add {R}. This mana lasts until end of combat.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static SOLDIER: CardDef = Token::SoldierToken.abilities(&[firebending(1)]).card();

pub static CARD: CardDef = Printed::CruelAdministrator
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::AttackedThisTurn(you())),
        whenever_attacks(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
