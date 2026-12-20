// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Director {2}{U}{U}
//! Creature — Human Wizard, 2/3
//!
//! {2}{U}{U}, {T}: Draw a card for each Wizard you control.
// End of the generated card header.
// Phase draft a65d4b9887c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideDirector
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}{U}"), &[CostPart::TAP])).effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Wizard),
                Filter::Whose(&Players::You),
            ]))),
        }),
    ])
    .card();
