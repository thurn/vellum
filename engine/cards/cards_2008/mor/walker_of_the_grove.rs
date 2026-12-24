// Generated from the card store by `just card header`: notes go below the end marker.
//! Walker of the Grove {6}{G}{G}
//! Creature — Elemental, 7/7
//!
//! When this creature leaves the battlefield, create a 4/4 green Elemental creature token.
//! Evoke {4}{G} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 52235e3e377b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Walker of the Grove
static ELEMENTAL: CardDef = Token::ElementalTokenG.card();

pub static CARD: CardDef = Printed::WalkerOfTheGrove
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES).effect(&create_tokens(you(), &ELEMENTAL, 1)),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{4}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ELEMENTAL]);
