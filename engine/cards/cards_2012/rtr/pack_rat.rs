// Generated from the card store by `just card header`: notes go below the end marker.
//! Pack Rat {1}{B}
//! Creature — Rat, */*
//!
//! Pack Rat's power and toughness are each equal to the number of Rats you control.
//! {2}{B}, Discard a card: Create a token that's a copy of this creature.
// End of the generated card header.
// Phase draft bacdb96a0a0f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PackRat
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Rat),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Rat),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::discard(Filter::Any)]))
            .effect(&create_copy(you(), this())),
    ])
    .card();
