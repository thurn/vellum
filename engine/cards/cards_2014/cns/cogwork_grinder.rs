// Generated from the card store by `just card header`: notes go below the end marker.
//! Cogwork Grinder {6}
//! Artifact Creature — Construct, 0/0
//!
//! Draft this card face up.
//! As you draft a card, you may remove it from the draft face down. (Those cards aren't in your
//! card pool.)
//! This creature enters with X +1/+1 counters on it, where X is the number of cards you removed
//! from the draft with cards named Cogwork Grinder.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CogworkGrinder
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::RemoveDrafted),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::RemovedFromDraft(Card::CogworkGrinder),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRINDER: &str = Card::CogworkGrinder;
    const RISE: &str = Card::RiseFromTheGrave;

    const fn removed(n: u16) -> DraftNotes {
        DraftNotes {
            card: Card::CogworkGrinder,
            removed: n,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Without a draft, it enters as a 0/0 and dies")
            .hand(P0, &[GRINDER])
            .battlefield(P0, &[Card::Forest; 6])
            .actions(&[
                ME.casts(GRINDER),
                Resolve,
                ME.has(Zone::Graveyard, GRINDER, 1),
            ]),
        Scenario::new("It enters with the counters its controller's draft notes")
            .noted_draft(P0, &[removed(3)])
            .hand(P0, &[GRINDER])
            .battlefield(P0, &[Card::Forest; 6])
            .actions(&[ME.casts(GRINDER), Resolve, ME.pt(GRINDER, 3, 3)]),
        Scenario::new("A stolen one reads its new controller's note")
            .interaction(&[RISE])
            .noted_draft(P0, &[removed(2)])
            .noted_draft(P1, &[removed(5)])
            .hand(P0, &[RISE])
            .battlefield(P0, &[Card::Swamp; 5])
            .graveyard(P1, &[GRINDER])
            .actions(&[ME.casts(RISE), Resolve, ME.pt(GRINDER, 2, 2)]),
    ];
}
