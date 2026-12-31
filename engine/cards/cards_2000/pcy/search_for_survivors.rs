// Generated from the card store by `just card header`: notes go below the end marker.
//! Search for Survivors {2}{R}
//! Sorcery
//!
//! Reorder your graveyard at random. An opponent chooses a card at random in your graveyard. If
//! it's a creature card, put it onto the battlefield. Otherwise, exile it.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearchForSurvivors
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&reorder_graveyard_at_random(you())),
        choose_at_random(cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
        if_else(
            Condition::Is(those(), Filter::Types(Types::CREATURE)),
            &put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            &exile(those()),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEARCH: &str = Card::SearchForSurvivors;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature card chosen at random enters the battlefield")
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[SEARCH])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[ME.casts(SEARCH), Resolve, ME.controls(Prop::Vanilla, 1)]),
        Scenario::new("a card that is not a creature is exiled")
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[SEARCH])
            .graveyard(P0, &[Prop::Instant])
            .actions(&[
                ME.casts(SEARCH),
                Resolve,
                ME.has(Zone::Exile, Prop::Instant, 1),
                ME.has(Zone::Graveyard, Prop::Instant, 0),
            ]),
        Scenario::new("an empty graveyard does nothing")
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[SEARCH])
            .actions(&[
                ME.casts(SEARCH),
                Resolve,
                ME.has(Zone::Graveyard, SEARCH, 1),
            ]),
    ];
}
