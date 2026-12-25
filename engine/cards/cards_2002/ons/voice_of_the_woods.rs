// Generated from the card store by `just card header`: notes go below the end marker.
//! Voice of the Woods {3}{G}{G}
//! Creature — Elf, 2/2
//!
//! Tap five untapped Elves you control: Create a 7/7 green Elemental creature token with trample.
//! (It can deal excess combat damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread 55a3b8f5a360, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Voice of the Woods
use vellum_card::cost::{Chosen, Measure};
static ELEMENTAL: CardDef = Token::ElementalToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::VoiceOfTheWoods
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(5),
        },
    )]))
    .effect(&create_tokens(you(), &ELEMENTAL, 1))])
    .card()
    .creating(&[&ELEMENTAL]);
