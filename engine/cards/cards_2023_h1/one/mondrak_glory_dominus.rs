// Generated from the card store by `just card header`: notes go below the end marker.
//! Mondrak, Glory Dominus {2}{W}{W}
//! Legendary Creature — Phyrexian Horror, 4/4
//!
//! If one or more tokens would be created under your control, twice that many of those tokens are
//! created instead.
//! {1}{W/P}{W/P}, Sacrifice two other artifacts and/or creatures: Put an indestructible counter on
//! Mondrak. ({W/P} can be paid with either {W} or 2 life.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::MondrakGloryDominus
    .abilities(&[
        Ability::replacing(&Replacement::tokens_created(
            Players::You,
            Rewrite::Multiply(2),
        )),
        Ability::activated(Cost::of(
            mana("{W/P}{W/P}{1}"),
            &[CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                    other: true,
                    measure: Measure::Count(2),
                },
            )],
        ))
        .effect(&add_counters(this(), CounterKind::Indestructible, 1)),
    ])
    .card();
