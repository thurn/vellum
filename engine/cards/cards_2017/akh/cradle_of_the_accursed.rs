// Generated from the card store by `just card header`: notes go below the end marker.
//! Cradle of the Accursed
//! Land — Desert
//!
//! {T}: Add {C}.
//! {3}, {T}, Sacrifice this land: Create a 2/2 black Zombie creature token. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (unread 16090fc3f200, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cradle of the Accursed
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::CradleOfTheAccursed
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&create_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
