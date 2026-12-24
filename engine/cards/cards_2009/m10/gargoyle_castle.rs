// Generated from the card store by `just card header`: notes go below the end marker.
//! Gargoyle Castle
//! Land
//!
//! {T}: Add {C}.
//! {5}, {T}, Sacrifice this land: Create a 3/4 colorless Gargoyle artifact creature token with
//! flying.
// End of the generated card header.
// Provisional (unread 2616fcd70967, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gargoyle Castle
static GARGOYLE: CardDef = Token::GargoyleToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GargoyleCastle
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &GARGOYLE, 1)),
    ])
    .card()
    .creating(&[&GARGOYLE]);
