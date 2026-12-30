// Generated from the card store by `just card header`: notes go below the end marker.
//! Keskit, the Flesh Sculptor {2}{B}
//! Legendary Creature — Phyrexian Human Artificer, 1/3
//!
//! {T}, Sacrifice three other artifacts and/or creatures: Look at the top three cards of your
//! library. Put two of them into your hand and the other into your graveyard.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::cost::{Chosen, Measure};

/// "Three other artifacts and/or creatures".
const SACRIFICED: Chosen = Chosen {
    zone: Zone::Battlefield,
    filter: Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
    other: true,
    measure: Measure::Count(3),
};

pub static CARD: CardDef = Printed::KeskitTheFleshSculptor
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(CostAction::Sacrifice, SACRIFICED),
        ]))
        .effect(&dig_choose(
            you(),
            3,
            &Choose {
                count: 2,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            LibraryRest::Graveyard,
        )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
