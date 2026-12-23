// Generated from the card store by `just card header`: notes go below the end marker.
//! Uktabi Wildcats {4}{G}
//! Creature — Cat, */*
//!
//! Uktabi Wildcats's power and toughness are each equal to the number of Forests you control.
//! {G}, Sacrifice a Forest: Regenerate this creature.
// End of the generated card header.
// Phase draft 2cd88aaee310: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UktabiWildcats
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Forest))],
        ))
        .effect(&regenerate(this())),
    ])
    .card();
