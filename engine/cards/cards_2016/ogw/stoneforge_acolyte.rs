// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoneforge Acolyte {W}
//! Creature — Kor Artificer Ally, 1/2
//!
//! Cohort — {T}, Tap an untapped Ally you control: Look at the top four cards of your library. You
//! may reveal an Equipment card from among them and put it into your hand. Put the rest on the
//! bottom of your library in any order.
// End of the generated card header.
// Provisional (unread 6a5f000bceb2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::StoneforgeAcolyte
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        ),
    ]))
    .effect(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::Subtype(Subtype::Equipment))),
        LibraryOrder::Any,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Cohort")])
    .card();
