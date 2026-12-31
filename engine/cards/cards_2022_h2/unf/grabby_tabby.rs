// Generated from the card store by `just card header`: notes go below the end marker.
//! Grabby Tabby {3}{G}
//! Creature — Cat Guest, 4/3
//!
//! This creature has vigilance as long as you control a stickered permanent.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrabbyTabby
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(exists(&permanents(Filter::All(&[
            Filter::Stickered(None),
            yours(),
        ])))),
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TABBY: &str = Card::GrabbyTabby;
    const ROBOT: &str = Card::Ticketomaton;
    const BEARS: &str = Prop::GreenCreature;
    /// Its art sticker comes with no ticket.
    const DANCER: &str = Card::ProficientPyrodancer;

    /// "Eldrazi Guacamole Tightrope", whose fourth sticker is a picture and whose tenth is a
    /// power and toughness for three tickets.
    const SIZES: &[vellum_card::SheetId] = &[vellum_card::SheetId::new(1)];
    /// "Wrinkly Monkey Shenanigans" and two more sheets of name stickers.
    const WORDS: &[vellum_card::SheetId] = &[
        vellum_card::SheetId::new(31),
        vellum_card::SheetId::new(36),
        vellum_card::SheetId::new(34),
    ];

    /// Player zero casts Ticketomaton, whose trigger puts a sticker on `on`.
    const fn scene(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[ROBOT])
            .battlefield(P0, &[TABBY, Card::Mountain, Card::Mountain, Card::Mountain])
            .interaction(&[ROBOT])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("with no stickered permanent, attacking taps it")
            .battlefield(P0, &[TABBY, BEARS])
            .actions(&[
                ME.attacks_with(TABBY),
                ME.done_attacking(),
                ME.tapped(TABBY, 1),
            ]),
        scene("an art sticker on itself gives it vigilance")
            .sticker_sheets(P0, SIZES)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(TABBY),
                ME.puts_sticker(0, 3),
                ME.attacks_with(TABBY),
                ME.tapped(TABBY, 0),
            ]),
        scene("a power and toughness sticker on itself gives it vigilance")
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Ticket,
                    count: 2,
                }],
            )
            .sticker_sheets(P0, SIZES)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(TABBY),
                ME.puts_sticker(0, 9),
                ME.pt(TABBY, 5, 3),
                ME.attacks_with(TABBY),
                ME.tapped(TABBY, 0),
            ]),
        Scenario::new("a name sticker on another permanent you control gives it vigilance")
            .hand(P0, &[ROBOT])
            .battlefield(
                P0,
                &[TABBY, BEARS, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .interaction(&[ROBOT])
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 2),
                ME.puts_words_after(0),
                ME.attacks_with(TABBY),
                ME.done_attacking(),
                ME.tapped(TABBY, 0),
            ]),
        Scenario::new("a flickered permanent keeps its sticker, so vigilance stays")
            .hand(P0, &[ROBOT, Card::Cloudshift])
            .battlefield(
                P0,
                &[
                    TABBY,
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                ],
            )
            .interaction(&[ROBOT, Card::Cloudshift])
            .sticker_sheets(P0, SIZES)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.casts(Card::Cloudshift),
                ME.targets(BEARS),
                Resolve,
                ME.passes(),
                ME.attacks_with(TABBY),
                ME.tapped(TABBY, 0),
            ]),
        Scenario::new("a permanent returned to hand and cast again has lost its sticker")
            .hand(P0, &[ROBOT, Card::Unsummon])
            .battlefield(
                P0,
                &[
                    TABBY,
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .interaction(&[ROBOT, Card::Unsummon])
            .sticker_sheets(P0, SIZES)
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.casts(Card::Unsummon),
                ME.targets(BEARS),
                Resolve,
                ME.casts(BEARS),
                Resolve,
                ME.passes(),
                ME.attacks_with(TABBY),
                ME.tapped(TABBY, 1),
            ]),
        Scenario::new("vigilance ends when another player takes the stickered permanent")
            .seats(3)
            .hand(P0, &[DANCER])
            .battlefield(
                P0,
                &[TABBY, BEARS, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .hand(P1, &[Card::ControlMagic])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .interaction(&[DANCER, Card::ControlMagic])
            .sticker_sheets(P0, SIZES)
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::ControlMagic),
                THEM.targets(BEARS),
                Resolve,
                advance_to(4, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TABBY),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.done_attacking(),
                ME.tapped(TABBY, 1),
            ]),
    ];
}
