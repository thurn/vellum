// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Clancaller {G}{G}
//! Creature — Elf Druid, 1/1
//!
//! Other Elves you control get +1/+1.
//! {4}{G}{G}, {T}: Search your library for a card named Elvish Clancaller, put it onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread b4559deab9a7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishClancaller
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{4}{G}{G}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::Named("Elvish Clancaller"),
            Found::OntoBattlefield,
        )),
    ])
    .card();
