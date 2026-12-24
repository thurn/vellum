// Generated from the card store by `just card header`: notes go below the end marker.
//! Birchlore Rangers {G}
//! Creature — Elf Druid Ranger, 1/1
//!
//! Tap two untapped Elves you control: Add one mana of any color.
//! Morph {G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Provisional (unread 2e1970e67aae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::BirchloreRangers
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
                other: false,
                measure: Measure::Count(2),
            },
        )]),
        ManaSet::any_color(1),
    )])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{G}")))])
    .card();
