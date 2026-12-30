// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfbriar Elemental {2}{G}{G}
//! Creature — Elemental, 4/4
//!
//! Multikicker {G} (You may pay an additional {G} any number of times as you cast this spell.)
//! When this creature enters, create a 2/2 green Wolf creature token for each time it was kicked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::WolfbriarElemental
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&create_tokens_arriving(
            you(),
            &WOLF,
            Amount::Paid(PaidAmount::TimesKicked),
            Arrival::NONE,
        )),
    ])
    .casting(&[CastingOption::Multikicker(mana("{G}"))])
    .card()
    .creating(&[&WOLF]);
