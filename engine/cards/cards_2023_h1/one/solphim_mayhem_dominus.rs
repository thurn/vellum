// Generated from the card store by `just card header`: notes go below the end marker.
//! Solphim, Mayhem Dominus {2}{R}{R}
//! Legendary Creature — Phyrexian Horror, 5/4
//!
//! If a source you control would deal noncombat damage to an opponent or a permanent an opponent
//! controls, it deals double that damage to that player or permanent instead.
//! {1}{R/P}{R/P}, Discard two cards: Put an indestructible counter on Solphim. ({R/P} can be paid
//! with either {R} or 2 life.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SolphimMayhemDominus
    .abilities(&[
        Ability::replacing(&damage_times(
            &const {
                DamageMatch {
                    source: Filter::Whose(&Players::You),
                    to: Some(Recipients::Both(
                        Players::EachOpponent,
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::Whose(&Players::EachOpponent),
                        },
                    )),
                    combat: Some(false),
                }
            },
            2,
        )),
        Ability::activated(Cost::of(
            mana("{1}{R/P}{R/P}"),
            &[CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    filter: Filter::Any,
                    other: false,
                    measure: Measure::Count(2),
                },
            )],
        ))
        .effect(&add_counters(this(), CounterKind::Indestructible, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
