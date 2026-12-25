// Generated from the card store by `just card header`: notes go below the end marker.
//! Network Terminal {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {1}, {T}, Tap another untapped artifact you control: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 77352604d45a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::NetworkTerminal
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]),
                        other: true,
                        measure: Measure::Count(1),
                    },
                ),
            ],
        ))
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
