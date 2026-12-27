// Generated from the card store by `just card header`: notes go below the end marker.
//! Dearly Departed {4}{W}{W}
//! Creature — Spirit, 5/5
//!
//! Flying
//! As long as this creature is in your graveyard, each Human creature you control enters with an
//! additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DearlyDeparted
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Human),
                yours(),
            ]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .in_graveyard()],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEPARTED: &str = Card::DearlyDeparted;
    const CAPTAIN: &str = Card::HamletCaptain;
    const CORPSE: &str = Card::WalkingCorpse;
    const DOOMSAYER: &str = Card::ThrabenDoomsayer;
    const COUNTER: CounterKind = CounterKind::PlusOne;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two Dearly Departed in a graveyard give a Human two counters")
            .interaction(&[CAPTAIN])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Swamp, Card::Swamp])
            .graveyard(P0, &[DEPARTED, DEPARTED])
            .hand(P0, &[CAPTAIN, CORPSE])
            .actions(&[
                ME.casts(CAPTAIN),
                Resolve,
                ME.counters(CAPTAIN, COUNTER, 2),
                ME.casts(CORPSE),
                Resolve,
                ME.counters(CORPSE, COUNTER, 0),
            ]),
        Scenario::new("Dearly Departed gives its counter to a Human token")
            .interaction(&[DOOMSAYER])
            .battlefield(P0, &[DOOMSAYER])
            .graveyard(P0, &[DEPARTED])
            .actions(&[
                ME.activates(DOOMSAYER, 0),
                Resolve,
                ME.token_pt("Human Token", 2, 2),
            ]),
        Scenario::new("Dearly Departed gives nothing from the battlefield or to an opponent")
            .interaction(&[CAPTAIN])
            .battlefield(P0, &[DEPARTED, Card::Forest, Card::Forest])
            .graveyard(P1, &[DEPARTED])
            .hand(P0, &[CAPTAIN])
            .actions(&[ME.casts(CAPTAIN), Resolve, ME.counters(CAPTAIN, COUNTER, 0)]),
    ];
}
