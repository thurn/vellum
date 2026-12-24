// Generated from the card store by `just card header`: notes go below the end marker.
//! Memorial to Glory
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! {3}{W}, {T}, Sacrifice this land: Create two 1/1 white Soldier creature tokens.
// End of the generated card header.
// Provisional (unread 66f885667cb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Memorial to Glory
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::MemorialToGlory
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(
            mana("{3}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&create_tokens(you(), &SOLDIER, 2)),
    ])
    .card()
    .creating(&[&SOLDIER]);
