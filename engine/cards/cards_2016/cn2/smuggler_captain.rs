// Generated from the card store by `just card header`: notes go below the end marker.
//! Smuggler Captain {3}{B}
//! Creature — Human Pirate, 2/2
//!
//! Draft this card face up.
//! As you draft a card, you may reveal it, note its name, then turn this card face down.
//! When this creature enters, you may search your library for a card with a name you noted for
//! cards named Smuggler Captain, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmugglerCaptain
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::NoteCardName),
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::NameNotedInDraft(Card::SmugglerCaptain),
                Found::RevealToHand,
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAPTAIN: &str = Card::SmugglerCaptain;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    const fn noted(names: &'static [&'static str]) -> DraftNotes {
        DraftNotes {
            card: Card::SmugglerCaptain,
            names,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("With no name noted, the search finds nothing")
            .hand(P0, &[CAPTAIN])
            .battlefield(P0, &[Card::Swamp; 4])
            .library(P0, &[BEARS, Card::Forest])
            .actions(&[
                ME.casts(CAPTAIN),
                Resolve,
                Resolve,
                ME.yes(),
                stack(0),
                ME.has(Zone::Hand, BEARS, 0),
                ME.has(Zone::Library, BEARS, 1),
            ]),
        Scenario::new("It finds a card with any of the names its controller noted")
            .noted_draft(P0, &[noted(&[GIANT, BEARS])])
            .noted_draft(P1, &[noted(&[Card::Forest])])
            .hand(P0, &[CAPTAIN])
            .battlefield(P0, &[Card::Swamp; 4])
            .library(P0, &[Card::Forest, BEARS])
            .actions(&[
                ME.casts(CAPTAIN),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks_up_to(BEARS),
                ME.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Library, Card::Forest, 1),
            ]),
        Scenario::new("A stolen Smuggler Captain reads the names its new controller noted")
            .interaction(&[Card::RiseFromTheGrave])
            .noted_draft(P0, &[noted(&[GIANT])])
            .noted_draft(P1, &[noted(&[BEARS])])
            .hand(P0, &[Card::RiseFromTheGrave])
            .battlefield(P0, &[Card::Swamp; 5])
            .graveyard(P1, &[CAPTAIN])
            .library(P0, &[BEARS, GIANT])
            .actions(&[
                ME.casts(Card::RiseFromTheGrave),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks_up_to(GIANT),
                ME.has(Zone::Hand, GIANT, 1),
                ME.has(Zone::Library, BEARS, 1),
            ]),
    ];
}
