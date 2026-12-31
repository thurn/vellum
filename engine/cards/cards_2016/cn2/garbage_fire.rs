// Generated from the card store by `just card header`: notes go below the end marker.
//! Garbage Fire {2}{R}
//! Instant
//!
//! Reveal this card as you draft it and note how many cards you've drafted this draft round,
//! including this card.
//! Garbage Fire deals damage to target creature equal to the highest number you noted for cards
//! named Garbage Fire.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GarbageFire
    .abilities(&[
        Ability::drafting(&Drafting::RevealAndNotePickNumber),
        Ability::spell()
            .recipient_first()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                amount: Amount::HighestNotedInDraft(Card::GarbageFire),
                to: Recipients::Permanents(target()),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIRE: &str = Card::GarbageFire;
    const GIANT: &str = Card::HillGiant;
    const AUTOMATON: &str = Card::LurkingAutomaton;

    const fn noted(highest: u16) -> DraftNotes {
        DraftNotes {
            card: Card::GarbageFire,
            highest,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Without a draft, Garbage Fire deals no damage")
            .hand(P0, &[FIRE])
            .battlefield(P0, &[Card::Mountain; 3])
            .battlefield(P1, &[GIANT])
            .actions(&[ME.casts(FIRE), Resolve, THEM.controls(GIANT, 1)]),
        Scenario::new("Garbage Fire deals the highest number its caster noted")
            .noted_draft(P0, &[noted(3)])
            .noted_draft(P1, &[noted(1)])
            .hand(P0, &[FIRE])
            .battlefield(P0, &[Card::Mountain; 3])
            .battlefield(P1, &[GIANT])
            .actions(&[ME.casts(FIRE), Resolve, THEM.has(Zone::Graveyard, GIANT, 1)]),
        Scenario::new("Garbage Fire deals no more than the number noted")
            .noted_draft(P0, &[noted(2)])
            .hand(P0, &[FIRE])
            .battlefield(P0, &[Card::Mountain; 3])
            .battlefield(P1, &[GIANT])
            .actions(&[ME.casts(FIRE), Resolve, THEM.controls(GIANT, 1)]),
        // Its ruling: a player who copies it and drafted none deals no damage.
        Scenario::new("A copied Garbage Fire reads the number its new controller noted")
            .interaction(&[Card::Twincast])
            .noted_draft(P0, &[noted(3)])
            .hand(P0, &[FIRE])
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P1, &[Card::Twincast])
            .battlefield(P1, &[Card::Island, Card::Island, GIANT])
            .actions(&[
                ME.casts(FIRE),
                THEM.casts(Card::Twincast),
                Resolve,
                THEM.controls(GIANT, 1),
                Resolve,
                THEM.has(Zone::Graveyard, GIANT, 1),
            ]),
        // One player's notes for two names: each card reads its own.
        Scenario::new("Garbage Fire and Lurking Automaton each read the notes for their own name")
            .interaction(&[AUTOMATON])
            .noted_draft(
                P0,
                &[
                    noted(3),
                    DraftNotes {
                        card: AUTOMATON,
                        highest: 9,
                        ..DraftNotes::NONE
                    },
                ],
            )
            .hand(P0, &[AUTOMATON, FIRE])
            .battlefield(P0, &[Card::Mountain; 8])
            .battlefield(P1, &[Card::SerraAngel])
            .actions(&[
                ME.casts(AUTOMATON),
                Resolve,
                ME.pt(AUTOMATON, 9, 9),
                ME.casts(FIRE),
                ME.targets(Card::SerraAngel),
                Resolve,
                THEM.controls(Card::SerraAngel, 1),
            ]),
    ];
}
