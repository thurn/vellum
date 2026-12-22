// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitu-Ghazi, the City-Tree
//! Land
//!
//! {T}: Add {C}.
//! {2}{G}{W}, {T}: Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Phase draft 82e5c8eb62c5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Vitu-Ghazi, the City-Tree
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef =
    Printed::VituGhaziTheCityTree
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::activated(Cost::of(mana("{2}{G}{W}"), &[CostPart::TAP]))
                .effect(&create_tokens(you(), &SAPROLING, 1)),
        ])
        .card()
        .creating(&[&SAPROLING]);
