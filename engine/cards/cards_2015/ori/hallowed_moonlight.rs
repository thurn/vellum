// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallowed Moonlight {1}{W}
//! Instant
//!
//! Until end of turn, if a creature would enter and it wasn't cast, exile it instead.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallowedMoonlight
    .abilities(&[Ability::spell().effect(&sequence(&[
        replace_until(
            &Replacement::enters_not_cast(&creature(), Zone::Exile),
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MOONLIGHT: &str = Card::HallowedMoonlight;
    const ALARM: &str = Card::RaiseTheAlarm;
    const WISP: &str = Card::Flickerwisp;
    const JACE: &str = Card::JaceBeleren;
    const BEARS: &str = Card::GrizzlyBears;
    const PLAINS: &str = Card::Plains;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        // Creature tokens weren't cast, so they are exiled instead and cease to exist;
        // Hallowed Moonlight also draws a card after installing the replacement.
        Scenario::new("Hallowed Moonlight exiles creature tokens and draws a card")
            .interaction(&[ALARM])
            .battlefield(P0, &[PLAINS, PLAINS])
            .battlefield(P1, &[PLAINS, PLAINS])
            .hand(P0, &[MOONLIGHT])
            .hand(P1, &[ALARM])
            .library(P0, &[PLAINS])
            .library(P1, &[PLAINS])
            .actions(&[
                ME.casts(MOONLIGHT),
                Resolve,
                ME.has(Zone::Hand, PLAINS, 1),
                ME.passes(),
                THEM.casts(ALARM),
                THEM.controls("Soldier Token", 0),
            ]),
        // A cast creature enters normally, while a creature returned from exile by Flickerwisp
        // wasn't cast and is exiled instead.
        Scenario::new("Hallowed Moonlight allows a cast creature and exiles a returning creature")
            .interaction(&[WISP])
            .battlefield(
                P0,
                &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, FOREST],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[MOONLIGHT, WISP, BEARS])
            .library(P0, &[PLAINS])
            .library(P1, &[PLAINS])
            .actions(&[
                ME.casts(MOONLIGHT),
                Resolve,
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.casts(WISP),
                Resolve,
                ME.controls(WISP, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
        // A returning planeswalker is not a creature, so it returns to the battlefield.
        Scenario::new("Hallowed Moonlight lets a returning planeswalker enter")
            .interaction(&[WISP, JACE])
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
            .battlefield(P1, &[JACE])
            .hand(P0, &[MOONLIGHT, WISP])
            .library(P0, &[PLAINS])
            .library(P1, &[PLAINS])
            .actions(&[
                ME.casts(MOONLIGHT),
                Resolve,
                ME.casts(WISP),
                Resolve,
                ME.targets(JACE),
                Resolve,
                THEM.has(Zone::Exile, JACE, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.controls(JACE, 1),
            ]),
        Scenario::new("Hallowed Moonlight exiles the creatures Rally the Ancestors would return")
            .interaction(&[
                Card::RallyTheAncestors,
                Card::PillarfieldOx,
                Card::SilvercoatLion,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .hand(P0, &[Card::HallowedMoonlight])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P1, &[Card::RallyTheAncestors])
            .graveyard(P1, &[Card::PillarfieldOx, Card::SilvercoatLion])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::cast(P1, Card::RallyTheAncestors),
                Action::answer(P1, DecisionKind::X, Pick::Number { n: 4 }),
                Action::cast(P0, Card::HallowedMoonlight),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::HallowedMoonlight),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::RallyTheAncestors),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::RallyTheAncestors),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::PillarfieldOx),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::PillarfieldOx),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::SilvercoatLion),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::SilvercoatLion),
                    count: 1,
                }),
            ]),
    ];
}
