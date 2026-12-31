// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Searcher {7}
//! Artifact Creature — Construct, 6/4
//!
//! Reveal this card as you draft it. Reveal the next card you draft and note its name.
//! When this creature enters, you may search your hand and/or library for a card with a name noted
//! as you drafted cards named Aether Searcher. You may cast it without paying its mana cost. If you
//! search your library this way, shuffle.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SEARCH: Effect = Effect::SearchZones {
    searcher: Players::You,
    owner: &Players::You,
    zones: &[Zone::Hand, Zone::Library],
    filter: Filter::NameNotedInDraft(Card::AetherSearcher),
    count: Amount::Fixed(1),
    found: Found::KeepWithoutShuffle,
    either: true,
};

pub static CARD: CardDef = Printed::AetherSearcher
    .abilities(&[
        Ability::drafting(&Drafting::RevealAndNoteNextName),
        when_enters(&sequence(&[
            may(you(), &SEARCH),
            may_cast_free(you(), those()),
            if_then(Condition::SearchedLibraryThisWay, &shuffle(you())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEARCHER: &str = Card::AetherSearcher;
    const BEARS: &str = Card::GrizzlyBears;
    const BEARS_NOTED: DraftNotes = DraftNotes {
        card: Card::AetherSearcher,
        names: &[BEARS],
        ..DraftNotes::NONE
    };
    const GIANT_NOTED: DraftNotes = DraftNotes {
        card: Card::AetherSearcher,
        names: &[Card::HillGiant],
        ..DraftNotes::NONE
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Without a draft it may search, finds nothing and casts nothing")
            .hand(P0, &[SEARCHER, BEARS])
            .battlefield(P0, &[Card::Forest; 7])
            .library(P0, &[BEARS, Card::Forest])
            .actions(&[
                ME.casts(SEARCHER),
                Resolve,
                Resolve,
                ME.yes(),
                ME.chooses_number(6),
                ME.has(Zone::Hand, BEARS, 1),
                ME.controls(BEARS, 0),
            ]),
        Scenario::new("It casts a card with a noted name from the library for free")
            .noted_draft(P0, &[BEARS_NOTED])
            .hand(P0, &[SEARCHER])
            .battlefield(P0, &[Card::Forest; 7])
            .library(P0, &[Card::Forest, BEARS])
            .actions(&[
                ME.casts(SEARCHER),
                Resolve,
                Resolve,
                ME.yes(),
                ME.chooses_number(6),
                ME.picks_up_to(BEARS),
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("A stolen Aether Searcher reads its new controller's noted names")
            .interaction(&[Card::RiseFromTheGrave])
            .noted_draft(P1, &[BEARS_NOTED])
            .noted_draft(P0, &[GIANT_NOTED])
            .hand(P0, &[Card::RiseFromTheGrave, Card::HillGiant, BEARS])
            .battlefield(P0, &[Card::Swamp; 5])
            .graveyard(P1, &[SEARCHER])
            .actions(&[
                ME.casts(Card::RiseFromTheGrave),
                Resolve,
                Resolve,
                ME.yes(),
                ME.chooses_number(5),
                ME.picks_up_to(Card::HillGiant),
                ME.chooses(DecisionKind::CastOffer, Card::HillGiant),
                Resolve,
                ME.controls(Card::HillGiant, 1),
                ME.has(Zone::Hand, BEARS, 1),
            ]),
    ];
}
