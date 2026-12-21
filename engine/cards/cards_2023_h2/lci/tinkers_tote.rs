// Generated from the card store by `just card header`: notes go below the end marker.
//! Tinker's Tote {2}{W}
//! Artifact
//!
//! When this artifact enters, create two 1/1 colorless Gnome artifact creature tokens.
//! {W}, Sacrifice this artifact: You gain 3 life.
// End of the generated card header.
// Phase draft 45f444b867e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Tinker's Tote
static GNOME: CardDef = Token::GnomeToken.card();

pub static CARD: CardDef = Printed::TinkersTote
    .abilities(&[
        when_enters(&create_tokens(you(), &GNOME, 2)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card()
    .creating(&[&GNOME]);
