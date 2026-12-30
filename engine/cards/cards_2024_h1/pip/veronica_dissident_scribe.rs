// Generated from the card store by `just card header`: notes go below the end marker.
//! Veronica, Dissident Scribe {2}{R}
//! Legendary Creature — Human Artificer Rogue, 3/3
//!
//! Menace
//! Whenever Veronica attacks, you may discard a card. If you do, draw a card.
//! Whenever you discard one or more nonland cards for the first time each turn, create a Junk
//! token. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library.
//! You may play that card this turn. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::JUNK;

static FIRST_NONLAND_DISCARD: Trigger = Trigger::of(
    TriggerEvent::Discards,
    vellum_card::Subject::A(Filter::Not(&Filter::Types(Types::LAND))),
)
.whose(Players::You)
.batched();

pub static CARD: CardDef = Printed::VeronicaDissidentScribe
    .keywords(Keywords::MENACE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::triggered(&FIRST_NONLAND_DISCARD)
            .first_time_each_turn()
            .effect(&create_tokens(you(), &JUNK, 1)),
    ])
    .card()
    .creating(&[&JUNK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::JUNK_TOKEN;

    const VERONICA: &str = Card::VeronicaDissidentScribe;
    const LOOTING: &str = Card::FaithlessLooting;
    const NONLAND: &str = Prop::Vanilla;
    const LIBRARY: &[&str] = &[Card::Forest; 8];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Discarding only lands leaves Veronica's first nonland discard to come")
            .interaction(&[LOOTING])
            .battlefield(P0, &[VERONICA, Card::Mountain])
            .hand(P0, &[LOOTING, Card::Plains, Card::Plains, NONLAND])
            .library(P0, LIBRARY)
            .actions(&[
                ME.casts(LOOTING),
                Resolve,
                ME.picks(Card::Plains),
                ME.picks(Card::Plains),
                stack(0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VERONICA),
                Resolve,
                ME.yes(),
                ME.picks(NONLAND),
                Resolve,
                ME.controls(JUNK_TOKEN, 1),
            ]),
        Scenario::new("A land and a nonland card discarded together make one Junk each turn")
            .interaction(&[LOOTING])
            .battlefield(P0, &[VERONICA, Card::Mountain])
            .hand(P0, &[LOOTING, Card::Plains, NONLAND, NONLAND, NONLAND])
            .library(P0, LIBRARY)
            .actions(&[
                ME.casts(LOOTING),
                Resolve,
                ME.picks(Card::Plains),
                ME.picks(NONLAND),
                Resolve,
                ME.controls(JUNK_TOKEN, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VERONICA),
                Resolve,
                ME.yes(),
                ME.picks(NONLAND),
                stack(0),
                ME.controls(JUNK_TOKEN, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VERONICA),
                Resolve,
                ME.yes(),
                ME.picks(NONLAND),
                Resolve,
                ME.controls(JUNK_TOKEN, 2),
            ]),
        Scenario::new("A nonland card discarded before Veronica entered means no Junk that turn")
            .interaction(&[LOOTING])
            .battlefield(P0, &[Card::Mountain; 5])
            .hand(
                P0,
                &[
                    LOOTING,
                    LOOTING,
                    VERONICA,
                    NONLAND,
                    NONLAND,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, LIBRARY)
            .actions(&[
                ME.casts(LOOTING),
                Resolve,
                ME.picks(NONLAND),
                ME.picks(Card::Plains),
                ME.casts(VERONICA),
                Resolve,
                ME.casts(LOOTING),
                Resolve,
                ME.picks(NONLAND),
                ME.picks(Card::Plains),
                stack(0),
                ME.controls(JUNK_TOKEN, 0),
            ]),
        Scenario::new("An opponent's nonland discard does not use up your first time")
            .interaction(&[Card::Thoughtseize])
            .battlefield(P0, &[VERONICA, Card::Swamp])
            .hand(P0, &[Card::Thoughtseize, NONLAND])
            .hand(P1, &[NONLAND])
            .library(P0, LIBRARY)
            .actions(&[
                ME.casts(Card::Thoughtseize),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Graveyard, NONLAND, 1),
                stack(0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VERONICA),
                Resolve,
                ME.yes(),
                Resolve,
                ME.controls(JUNK_TOKEN, 1),
            ]),
        Scenario::new("Veronica's Junk exiles your top card, which you may play this turn")
            .battlefield(P0, &[VERONICA])
            .hand(P0, &[NONLAND])
            .library(P0, &[Card::Island, Card::Plains, Card::Forest])
            .library(P1, &[Card::Swamp, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VERONICA),
                Resolve,
                ME.yes(),
                Resolve,
                ME.controls(JUNK_TOKEN, 1),
                advance_to(1, TurnStep::PostcombatMain),
                ME.activates(JUNK_TOKEN, 0),
                ME.controls(JUNK_TOKEN, 0),
                Resolve,
                ME.has(Zone::Exile, Card::Plains, 1),
                ME.has(Zone::Library, Card::Forest, 1),
                THEM.has(Zone::Library, Card::Swamp, 2),
                ME.plays(Card::Plains),
                ME.controls(Card::Plains, 1),
            ]),
        Scenario::new("A tapped Junk from Veronica cannot be activated")
            .permanents(P0, &[Permanent::token(JUNK_TOKEN).tapped()])
            .battlefield(P0, &[VERONICA, Card::Forest])
            .hand(P0, &[Card::Forest])
            .library(P0, &[Card::Plains])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
