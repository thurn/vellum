// Generated from the card store by `just card header`: notes go below the end marker.
//! Stitcher's Apprentice {1}{U}
//! Creature — Homunculus, 1/2
//!
//! {1}{U}, {T}: Create a 2/2 blue Homunculus creature token, then sacrifice a creature.
// End of the generated card header.
// Provisional (unread 35958faf7c03, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stitcher's Apprentice
static HOMUNCULUS: CardDef = Token::HomunculusToken.card();

pub static CARD: CardDef = Printed::StitchersApprentice
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP])).effect(&sequence(&[
            create_tokens(you(), &HOMUNCULUS, 1),
            sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&HOMUNCULUS]);
