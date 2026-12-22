// Generated from the card store by `just card header`: notes go below the end marker.
//! Foundry of the Consuls
//! Land
//!
//! {T}: Add {C}.
//! {5}, {T}, Sacrifice this land: Create two 1/1 colorless Thopter artifact creature tokens with
//! flying.
// End of the generated card header.
// Phase draft 75e49adf6a92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Foundry of the Consuls
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FoundryOfTheConsuls
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &THOPTER, 2)),
    ])
    .card()
    .creating(&[&THOPTER]);
