// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Gorilla {4}{G}
//! Creature — Ape, 3/3
//!
//! {U}{B}, {T}, Sacrifice this creature: Target creature gets -3/-3 until end of turn. Draw a card.
// End of the generated card header.
// Phase draft 463eaa1ba0a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageGorilla
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}{B}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
