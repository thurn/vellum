// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of Cloverdell {5}{G}{G}
//! Creature — Treefolk Shaman, 4/5
//!
//! When this creature enters, create three 1/1 white Kithkin Soldier creature tokens.
//! {G}, Sacrifice a Kithkin: You gain 1 life.
// End of the generated card header.
// Phase draft 635b48d3b678: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Guardian of Cloverdell
static KITHKIN_SOLDIER: CardDef = Token::KithkinSoldierToken.card();

pub static CARD: CardDef = Printed::GuardianOfCloverdell
    .abilities(&[
        when_enters(&create_tokens(you(), &KITHKIN_SOLDIER, 3)),
        Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Kithkin))],
        ))
        .effect(&gain_life(you(), 1)),
    ])
    .card()
    .creating(&[&KITHKIN_SOLDIER]);
