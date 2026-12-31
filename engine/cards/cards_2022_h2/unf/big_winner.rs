// Generated from the card store by `just card header`: notes go below the end marker.
//! Big Winner {3}{R}
//! Creature — Ogre Warrior Guest, 5/2
//!
//! This creature has trample as long as you control a stickered permanent.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BigWinner
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(exists(&permanents(Filter::All(&[
            Filter::Stickered(None),
            yours(),
        ])))),
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Eldrazi Guacamole Tightrope": a free name sticker, a free art sticker and a power and
    /// toughness sticker for two tickets.
    const SHEETS: &[vellum_card::SheetId] = &[vellum_card::SheetId::new(1)];
    const NAME: u8 = 0;
    const ART: u8 = 3;
    const SIZE: u8 = 8;
    const BIG: &str = Card::BigWinner;
    const ROBOT: &str = Card::Ticketomaton;
    const BEARS: &str = Card::GrizzlyBears;
    const RAY: &str = Card::RayOfCommand;
    const LANDS: &[&str] = &[
        BIG,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Island,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];
    const LANDS_AND_BEARS: &[&str] = &[
        BIG,
        BEARS,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Island,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a name sticker on Big Winner itself gives it trample")
            .interaction(&[ROBOT])
            .hand(P0, &[ROBOT])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[BEARS])
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BIG),
                ME.puts_sticker(0, NAME),
                // The name sticker's word goes before the first word of the name.
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BIG),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        Scenario::new("an art sticker on another permanent gives Big Winner trample")
            .interaction(&[ROBOT])
            .hand(P0, &[ROBOT])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[BEARS])
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(ROBOT),
                ME.puts_sticker(0, ART),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BIG),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        Scenario::new("a power and toughness sticker gives Big Winner trample")
            .interaction(&[ROBOT])
            .hand(P0, &[ROBOT])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[BEARS])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Ticket,
                    count: 1,
                }],
            )
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(ROBOT),
                ME.puts_sticker(0, SIZE),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BIG),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        Scenario::new("Big Winner loses trample when its only stickered permanent is stolen")
            .interaction(&[ROBOT, RAY])
            .hand(P0, &[ROBOT])
            .hand(P1, &[RAY])
            .battlefield(P0, LANDS_AND_BEARS)
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(ROBOT),
                THEM.passes(),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, ART),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.casts(RAY),
                THEM.targets(BEARS),
                ME.attacks_with(BIG),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("a stickered permanent returned to hand and recast has lost its sticker")
            .interaction(&[ROBOT, Card::Unsummon])
            .hand(P0, &[ROBOT, Card::Unsummon])
            .battlefield(P0, LANDS_AND_BEARS)
            .battlefield(P1, &[BEARS])
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, ART),
                ME.casts(Card::Unsummon),
                ME.targets(BEARS),
                Resolve,
                ME.casts(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BIG),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("a stickered creature that dies and returns still gives trample")
            .interaction(&[ROBOT, Card::Murder, Card::Zombify])
            .hand(P0, &[ROBOT, Card::Murder, Card::Zombify])
            .battlefield(P0, LANDS_AND_BEARS)
            .battlefield(P1, &[BEARS])
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, ART),
                ME.casts(Card::Murder),
                ME.targets(BEARS),
                Resolve,
                ME.casts(Card::Zombify),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BIG),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        Scenario::new("another player's stickered permanent gives Big Winner nothing")
            .interaction(&[ROBOT, Card::Cloudshift])
            .seats(3)
            .battlefield(P0, &[BIG])
            .battlefield(P1, &[BEARS])
            .battlefield(P2, &[ROBOT, Card::Plains])
            .hand(P2, &[Card::Cloudshift])
            .sticker_sheets(P2, SHEETS)
            .actions(&[
                Player(P2).casts(Card::Cloudshift),
                Resolve,
                Resolve,
                Player(P2).puts_sticker(0, ART),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BIG),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                Player(P1).chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                Player(P1).life(20),
            ]),
    ];
}
