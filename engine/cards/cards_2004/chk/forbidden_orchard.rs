// Generated from the card store by `just card header`: notes go below the end marker.
//! Forbidden Orchard
//! Land
//!
//! {T}: Add one mana of any color.
//! Whenever you tap this land for mana, target opponent creates a 1/1 colorless Spirit creature
//! token.
// End of the generated card header.
// Phase draft cc601c8214ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Forbidden Orchard
use vellum_card::SpecIx;
static SPIRIT: CardDef = Token::SpiritToken.card();

pub static CARD: CardDef = Printed::ForbiddenOrchard
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::triggered(&Trigger::tapped_for_mana(
            vellum_card::Subject::This,
            Players::You,
        ))
        .target(&TargetSpec::opponent())
        .effect(&create_tokens(Players::Target(SpecIx::new(0)), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
