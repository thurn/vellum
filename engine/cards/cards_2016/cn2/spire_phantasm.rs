// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire Phantasm {2}{U}{U}
//! Creature — Gargoyle Illusion, 3/2
//!
//! Reveal this card as you draft it. The next time a player drafts a card from this booster pack,
//! guess that card's name. Then that player reveals the drafted card.
//! Flying
//! When this creature enters, if you guessed correctly for a card named Spire Phantasm, draw a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpirePhantasm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::drafting(&Drafting::RevealAndGuessNext),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::GuessedInDraft(Card::SpirePhantasm))
            .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).before_keywords()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHANTASM: &str = Card::SpirePhantasm;
    const GUESSED: DraftNotes = DraftNotes {
        card: Card::SpirePhantasm,
        guessed: true,
        ..DraftNotes::NONE
    };

    pub const SCENARIOS: &[Scenario] = &[
        // The condition fails as it enters, so the ability never triggers.
        Scenario::new("Without a draft, Spire Phantasm's ability doesn't trigger")
            .hand(P0, &[PHANTASM])
            .battlefield(P0, &[Card::Island; 4])
            .actions(&[
                ME.casts(PHANTASM),
                Resolve,
                stack(0),
                ME.controls(PHANTASM, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("It draws a card for a player who guessed correctly")
            .noted_draft(P0, &[GUESSED])
            .hand(P0, &[PHANTASM])
            .battlefield(P0, &[Card::Island; 4])
            .actions(&[
                ME.casts(PHANTASM),
                Resolve,
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Only its controller's own guess counts for Spire Phantasm")
            .seats(3)
            .noted_draft(P1, &[GUESSED])
            .noted_draft(P2, &[GUESSED])
            .hand(P0, &[PHANTASM])
            .battlefield(P0, &[Card::Island; 4])
            .actions(&[
                ME.casts(PHANTASM),
                Resolve,
                stack(0),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
