// Generated from the card store by `just card header`: notes go below the end marker.
//! Jund Battlemage {2}{R}
//! Creature — Human Shaman, 2/2
//!
//! {B}, {T}: Target player loses 1 life.
//! {G}, {T}: Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Phase draft 120e5acb0ff0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Jund Battlemage
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::JundBattlemage
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&lose_life(target_player(), 1)),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &SAPROLING,
            1,
        )),
    ])
    .card()
    .creating(&[&SAPROLING]);
