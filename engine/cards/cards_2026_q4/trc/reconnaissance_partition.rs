// Generated from the card store by `just card header`: notes go below the end marker.
//! Reconnaissance Partition {4}
//! Artifact Creature — Borg, 3/3
//!
//! This creature enters with two charge counters on it.
//! {T}, Remove a counter from this creature: Choose one —
//! • Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//! • Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReconnaissancePartition
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(2),
        )),
        Ability::activated_modal(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove_any()]),
            &Modal::choose_one(&[
                Mode::new(
                    &Effect::Search {
                        player: you(),
                        filter: Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Supertypes(Supertypes::BASIC),
                        ]),
                        count: Amount::Fixed(1),
                        found: Found::OntoBattlefieldTapped,
                    },
                    &[],
                ),
                Mode::new(&draw(you(), 1), &[]),
            ]),
        ),
    ])
    .card();
