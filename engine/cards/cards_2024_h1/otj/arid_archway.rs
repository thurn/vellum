// Generated from the card store by `just card header`: notes go below the end marker.
//! Arid Archway
//! Land — Desert
//!
//! This land enters tapped.
//! When this land enters, return a land you control to its owner's hand. If another Desert was
//! returned this way, surveil 1. (Look at the top card of your library. You may put it into your
//! graveyard.)
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_YOU_CONTROL: Objects = permanents_controlled_by(&Players::You, land());

pub static CARD: CardDef = Printed::AridArchway
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&sequence(&[
            choose(
                you(),
                LANDS_YOU_CONTROL,
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            // "Another" is asked before the return: Arid Archway may return itself, and once
            // it has left the battlefield it can no longer be told apart from the others.
            if_else(
                Condition::Is(
                    Objects::Other(&Objects::Those),
                    Filter::Subtype(Subtype::Desert),
                ),
                &sequence(&[return_to_hand(those()), surveil(you(), 1)]),
                &return_to_hand(those()),
            ),
        ])),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCHWAY: &str = Card::AridArchway;

    pub const SCENARIOS: &[Scenario] = &[
        // The land that was returned is Arid Archway itself, so no other Desert was returned.
        Scenario::new("Arid Archway returns itself and does not surveil")
            .hand(P0, &[ARCHWAY])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                ME.plays(ARCHWAY),
                Resolve,
                ME.has(Zone::Hand, ARCHWAY, 1),
                ME.passes(),
            ]),
    ];
}
