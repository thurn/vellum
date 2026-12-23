// Generated from the card store by `just card header`: notes go below the end marker.
//! Courier's Briefcase {1}{G}
//! Artifact — Treasure
//!
//! When this artifact enters, create a 1/1 green and white Citizen creature token.
//! {T}, Sacrifice this artifact: Add one mana of any color.
//! {W}{U}{B}{R}{G}, {T}, Sacrifice this artifact: Draw three cards.
// End of the generated card header.
// Phase draft 3eaf1cd47d29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Courier's Briefcase
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::CouriersBriefcase
    .abilities(&[
        when_enters(&create_tokens(you(), &CITIZEN, 1)),
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1)),
        Ability::activated(Cost::of(
            mana("{W}{U}{B}{R}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 3)),
    ])
    .card()
    .creating(&[&CITIZEN]);
