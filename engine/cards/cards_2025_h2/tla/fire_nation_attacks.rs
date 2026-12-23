// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Attacks {4}{R}
//! Instant
//!
//! Create two 2/2 red Soldier creature tokens with firebending 1. (Whenever a creature with
//! firebending 1 attacks, add {R}. This mana lasts until end of combat.)
//! Flashback {8}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static SOLDIER: CardDef = Token::SoldierToken.abilities(&[firebending(1)]).card();

pub static CARD: CardDef = Printed::FireNationAttacks
    .casting(&[CastingOption::Flashback {
        cost: mana("{8}{R}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SOLDIER, 2))])
    .card()
    .creating(&[&SOLDIER]);
