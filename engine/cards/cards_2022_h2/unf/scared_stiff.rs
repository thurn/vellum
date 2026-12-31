// Generated from the card store by `just card header`: notes go below the end marker.
//! Scared Stiff {2}{B}
//! Creature — Zombie Coward Guest, 3/2
//!
//! This creature has menace as long as you control a stickered permanent.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScaredStiff
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[Filter::Stickered(None), Filter::Whose(&Players::You)]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::MENACE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Eldrazi Guacamole Tightrope": slot 3 is its first picture, slot 8 a 1/4 for two tickets.
    const SIZE_SHEET: &[vellum_card::SheetId] = &[vellum_card::SheetId::new(1)];
    /// "Wrinkly", "Monkey" and "Shenanigans", for a name sticker.
    const WORD_SHEET: &[vellum_card::SheetId] = &[vellum_card::SheetId::new(31)];
    const STIFF: &str = Card::ScaredStiff;
    const ROBOT: &str = Card::Ticketomaton;
    const STONE: &str = Card::MindStone;
    const GIANT: &str = Card::HillGiant;
    const SWAMPS: &[&str] = &[
        STIFF,
        STONE,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("with no stickered permanent one creature can block Scared Stiff")
            .battlefield(P0, &[STIFF])
            .battlefield(P1, &[GIANT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(STIFF),
                THEM.chooses(DecisionKind::Blocker, GIANT),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("an art sticker on Scared Stiff itself gives it menace")
            .interaction(&[ROBOT, STONE])
            .hand(P0, &[ROBOT])
            .battlefield(P0, SWAMPS)
            .battlefield(P1, &[GIANT])
            .sticker_sheets(P0, SIZE_SHEET)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(STIFF),
                ME.puts_sticker(0, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(STIFF),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        Scenario::new("a power and toughness sticker on another permanent gives menace")
            .interaction(&[ROBOT, STONE])
            .hand(P0, &[ROBOT])
            .battlefield(P0, SWAMPS)
            .battlefield(P1, &[GIANT])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Ticket,
                    count: 1,
                }],
            )
            .sticker_sheets(P0, SIZE_SHEET)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(ROBOT),
                ME.puts_sticker(0, 8),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(STIFF),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        Scenario::new("a name sticker on a noncreature permanent gives menace")
            .interaction(&[ROBOT, STONE])
            .hand(P0, &[ROBOT])
            .battlefield(P0, SWAMPS)
            .battlefield(P1, &[GIANT])
            .sticker_sheets(P0, WORD_SHEET)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(STONE),
                ME.puts_sticker(0, 1),
                ME.puts_words_after(0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(STIFF),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        Scenario::new("giving away the only stickered permanent takes menace away")
            .interaction(&[ROBOT, STONE, Card::Donate])
            .hand(P0, &[ROBOT, Card::Donate])
            .battlefield(P0, SWAMPS)
            .battlefield(P1, &[GIANT])
            .sticker_sheets(P0, SIZE_SHEET)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(STONE),
                ME.puts_sticker(0, 3),
                ME.casts(Card::Donate),
                ME.targets_player(THEM),
                ME.targets(STONE),
                Resolve,
                THEM.controls(STONE, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(STIFF),
                THEM.chooses(DecisionKind::Blocker, GIANT),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("menace ends as the stickered permanent dies and returns with its sticker")
            .interaction(&[ROBOT, Card::Murder, Card::Zombify])
            .hand(P0, &[ROBOT, Card::Murder, Card::Zombify])
            .battlefield(
                P0,
                &[
                    STIFF,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::GrizzlyBears,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[GIANT])
            .sticker_sheets(P0, SIZE_SHEET)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::GrizzlyBears),
                ME.puts_sticker(0, 3),
                ME.casts(Card::Murder),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.casts(Card::Zombify),
                ME.attacks_with(STIFF),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        Scenario::new("a permanent that dies takes menace with it")
            .interaction(&[ROBOT, Card::Murder])
            .hand(P0, &[ROBOT, Card::Murder])
            .battlefield(
                P0,
                &[
                    STIFF,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::GrizzlyBears,
                ],
            )
            .battlefield(P1, &[GIANT])
            .sticker_sheets(P0, SIZE_SHEET)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::GrizzlyBears),
                ME.puts_sticker(0, 3),
                ME.casts(Card::Murder),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(STIFF),
                THEM.chooses(DecisionKind::Blocker, GIANT),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("a permanent bounced and recast has lost its sticker")
            .interaction(&[ROBOT, Card::Unsummon])
            .hand(P0, &[ROBOT, Card::Unsummon])
            .battlefield(
                P0,
                &[
                    STIFF,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::GrizzlyBears,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[GIANT])
            .sticker_sheets(P0, SIZE_SHEET)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::GrizzlyBears),
                ME.puts_sticker(0, 3),
                ME.casts(Card::Unsummon),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.casts(Card::GrizzlyBears),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(STIFF),
                THEM.chooses(DecisionKind::Blocker, GIANT),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("another player's stickered permanent does not count at a table of three")
            .interaction(&[Card::ProficientPyrodancer])
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[Card::ProficientPyrodancer])
            .battlefield(P0, &[STIFF])
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .battlefield(P2, &[GIANT])
            .sticker_sheets(P1, SIZE_SHEET)
            .actions(&[
                THEM.casts(Card::ProficientPyrodancer),
                Resolve,
                Resolve,
                THEM.puts_sticker(0, 3),
                Player(P2).passes(),
                Player(P2).done_attacking(),
                advance_to(4, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(STIFF),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                Player(P2).chooses(DecisionKind::Blocker, GIANT),
                advance_to(4, TurnStep::EndOfCombat),
                Player(P2).life(20),
            ]),
    ];
}
