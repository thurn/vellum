// Generated from the card store by `just card header`: notes go below the end marker.
//! Akul the Unrepentant {B}{B}{R}{R}
//! Legendary Creature — Scorpion Dragon Rogue, 5/5
//!
//! Flying, trample
//! Sacrifice three other creatures: You may put a creature card from your hand onto the
//! battlefield. Activate only as a sorcery and only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THREE_OTHERS: CostPart = CostPart::Chosen(
    CostAction::Sacrifice,
    Chosen {
        zone: Zone::Battlefield,
        filter: creature(),
        other: true,
        measure: Measure::Count(3),
    },
);

pub static CARD: CardDef = Printed::AkulTheUnrepentant
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::activated(Cost::part(&THREE_OTHERS))
        .effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]))
        .as_a_sorcery()
        .once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
