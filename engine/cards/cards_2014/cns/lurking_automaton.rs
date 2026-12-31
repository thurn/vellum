// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Automaton {5}
//! Artifact Creature — Construct, 0/0
//!
//! Reveal this card as you draft it and note how many cards you've drafted this draft round,
//! including this card.
//! This creature enters with X +1/+1 counters on it, where X is the highest number you noted for
//! cards named Lurking Automaton.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingAutomaton
    .abilities(&[
        Ability::drafting(&Drafting::RevealAndNotePickNumber),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::HighestNotedInDraft(Card::LurkingAutomaton),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AUTOMATON: &str = Card::LurkingAutomaton;
    const RISE: &str = Card::RiseFromTheGrave;

    const fn noted(n: u16) -> DraftNotes {
        DraftNotes {
            card: Card::LurkingAutomaton,
            highest: n,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Without a draft, it enters as a 0/0 and dies")
            .hand(P0, &[AUTOMATON])
            .battlefield(P0, &[Card::Forest; 5])
            .actions(&[
                ME.casts(AUTOMATON),
                Resolve,
                ME.has(Zone::Graveyard, AUTOMATON, 1),
            ]),
        Scenario::new("It enters with the counters its controller's draft notes")
            .noted_draft(P0, &[noted(4)])
            .hand(P0, &[AUTOMATON])
            .battlefield(P0, &[Card::Forest; 5])
            .actions(&[ME.casts(AUTOMATON), Resolve, ME.pt(AUTOMATON, 4, 4)]),
        Scenario::new("A stolen one reads its new controller's note")
            .interaction(&[RISE])
            .noted_draft(P0, &[noted(2)])
            .noted_draft(P1, &[noted(9)])
            .hand(P0, &[RISE])
            .battlefield(P0, &[Card::Swamp; 5])
            .graveyard(P1, &[AUTOMATON])
            .actions(&[ME.casts(RISE), Resolve, ME.pt(AUTOMATON, 2, 2)]),
    ];
}
