// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyretic Hunter {4}{R}
//! Creature — Elemental Cat, 0/0
//!
//! Reveal this card as you draft it and note how many cards you've drafted this draft round,
//! including this card.
//! Menace (This creature can't be blocked except by two or more creatures.)
//! This creature enters with X +1/+1 counters on it, where X is the highest number you noted for
//! cards named Pyretic Hunter.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyreticHunter
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::drafting(&Drafting::RevealAndNotePickNumber),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::HighestNotedInDraft(Card::PyreticHunter),
        )),
    ])
    .wordings(&[Wording::of(0).before_keywords()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HUNTER: &str = Card::PyreticHunter;
    const RISE: &str = Card::RiseFromTheGrave;

    const fn noted(highest: u16) -> DraftNotes {
        DraftNotes {
            card: Card::PyreticHunter,
            highest,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Without a draft, it enters as a 0/0 and dies")
            .hand(P0, &[HUNTER])
            .battlefield(P0, &[Card::Mountain; 5])
            .actions(&[
                ME.casts(HUNTER),
                Resolve,
                ME.has(Zone::Graveyard, HUNTER, 1),
            ]),
        Scenario::new("It enters with the highest number its controller noted in counters")
            .noted_draft(P0, &[noted(4)])
            .hand(P0, &[HUNTER])
            .battlefield(P0, &[Card::Mountain; 5])
            .actions(&[ME.casts(HUNTER), Resolve, ME.pt(HUNTER, 4, 4)]),
        Scenario::new("A stolen one reads its new controller's note")
            .interaction(&[RISE])
            .noted_draft(P0, &[noted(2)])
            .noted_draft(P1, &[noted(9)])
            .hand(P0, &[RISE])
            .battlefield(P0, &[Card::Swamp; 5])
            .graveyard(P1, &[HUNTER])
            .actions(&[ME.casts(RISE), Resolve, ME.pt(HUNTER, 2, 2)]),
    ];
}
