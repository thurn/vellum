// Generated from the card store by `just card header`: notes go below the end marker.
//! Wee Champion {R}
//! Creature — Minotaur Child Guest, 0/1
//!
//! Whenever you place a sticker, this creature gets +1/+1 until end of turn. If it's an art
//! sticker, instead put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeeChampion
    .abilities(&[Ability::triggered(&Trigger::puts_sticker(
        Players::You,
        None,
        vellum_card::Subject::A(Filter::Any),
    ))
    .effect(&if_else(
        Condition::PlacedSticker(StickerKind::Art),
        &add_counters(this(), CounterKind::PlusOne, 1),
        &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Eldrazi Guacamole Tightrope": name stickers are slots 0 to 2 and art stickers 3 to 5.
    const SHEETS: &[SheetId] = &[SheetId::new(1)];
    const NAME: u8 = 0;
    const ART: u8 = 3;
    const WEE: &str = Card::WeeChampion;
    const BEARS: &str = Card::GrizzlyBears;
    /// Each places a sticker: Ticketomaton of any kind as it enters, Proficient Pyrodancer an art
    /// sticker as it enters, and Tusk and Whiskers of any kind at instant speed.
    const ROBOT: &str = Card::Ticketomaton;
    const DANCER: &str = Card::ProficientPyrodancer;
    const TUSK: &str = Card::TuskAndWhiskers;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an art sticker gives a counter and nothing until end of turn")
            .hand(P0, &[DANCER])
            .battlefield(
                P0,
                &[WEE, BEARS, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER])
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, ART),
                Resolve,
                ME.counters(WEE, CounterKind::PlusOne, 1),
                ME.pt(WEE, 1, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.pt(WEE, 1, 2),
            ]),
        Scenario::new("a sticker on a noncreature permanent triggers it")
            .hand(P0, &[DANCER])
            .battlefield(
                P0,
                &[
                    WEE,
                    Card::LeoninScimitar,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER])
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::LeoninScimitar),
                ME.puts_sticker(0, ART),
                Resolve,
                ME.counters(WEE, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("another sticker gives +1/+1 that wears off")
            .hand(P0, &[ROBOT])
            .battlefield(
                P0,
                &[WEE, BEARS, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[ROBOT])
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, NAME),
                ME.puts_words_after(0),
                Resolve,
                ME.counters(WEE, CounterKind::PlusOne, 0),
                ME.pt(WEE, 1, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.pt(WEE, 0, 1),
            ]),
        Scenario::new("each successive sticker triggers it once")
            .hand(P0, &[DANCER, ROBOT])
            .battlefield(
                P0,
                &[
                    WEE,
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER, ROBOT])
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, ART),
                stack(1),
                Resolve,
                ME.pt(WEE, 1, 2),
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(WEE),
                ME.puts_sticker(0, NAME),
                ME.puts_words_after(0),
                stack(1),
                Resolve,
                ME.counters(WEE, CounterKind::PlusOne, 1),
                ME.pt(WEE, 2, 3),
            ]),
        Scenario::new("after cleanup only the art sticker's counter is left")
            .hand(P0, &[ROBOT, DANCER])
            .battlefield(
                P0,
                &[
                    WEE,
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER, ROBOT])
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, NAME),
                ME.puts_words_after(0),
                Resolve,
                ME.pt(WEE, 1, 2),
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, ART),
                Resolve,
                ME.pt(WEE, 2, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.counters(WEE, CounterKind::PlusOne, 1),
                ME.pt(WEE, 1, 2),
            ]),
        Scenario::new("a sticker that follows its object to another zone is not placed again")
            .hand(P0, &[DANCER, Card::Murder, Card::Zombify])
            .battlefield(
                P0,
                &[
                    WEE,
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER, Card::Murder, Card::Zombify])
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, ART),
                Resolve,
                ME.casts(Card::Murder),
                ME.targets(BEARS),
                Resolve,
                stack(0),
                ME.casts(Card::Zombify),
                Resolve,
                stack(0),
                ME.counters(WEE, CounterKind::PlusOne, 1),
                ME.pt(WEE, 1, 2),
            ]),
        Scenario::new("another player's sticker does not trigger it")
            .at(1, P1, TurnStep::PrecombatMain)
            .hand(P0, &[Card::Unsummon])
            .battlefield(P0, &[WEE, Card::Island])
            .hand(P1, &[DANCER])
            .battlefield(P1, &[BEARS, Card::Mountain, Card::Mountain, Card::Mountain])
            .sticker_sheets(P1, SHEETS)
            .interaction(&[DANCER, Card::Unsummon])
            .actions(&[
                THEM.casts(DANCER),
                Resolve,
                Resolve,
                THEM.picks_up_to(BEARS),
                THEM.puts_sticker(0, ART),
                stack(0),
                ME.counters(WEE, CounterKind::PlusOne, 0),
                ME.pt(WEE, 0, 1),
            ]),
        Scenario::new("once taken it triggers for its new controller's stickers only")
            .at(1, P1, TurnStep::PrecombatMain)
            .hand(P1, &[Card::ActOfTreason, DANCER])
            .battlefield(
                P1,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(
                P0,
                &[
                    WEE,
                    TUSK,
                    BEARS,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .sticker_sheets(P0, SHEETS)
            .sticker_sheets(P1, SHEETS)
            .interaction(&[Card::ActOfTreason, DANCER, TUSK])
            .actions(&[
                THEM.casts(Card::ActOfTreason),
                THEM.targets(WEE),
                Resolve,
                THEM.passes(),
                ME.activates(TUSK, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, ART),
                stack(0),
                THEM.pt(WEE, 0, 1),
                THEM.casts(DANCER),
                Resolve,
                Resolve,
                THEM.puts_sticker(0, ART),
                Resolve,
                THEM.counters(WEE, CounterKind::PlusOne, 1),
                THEM.pt(WEE, 1, 2),
            ]),
        Scenario::new("its trigger still grows it after another player takes it")
            .battlefield(
                P0,
                &[
                    WEE,
                    TUSK,
                    BEARS,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::Forest])
            .hand(P1, &[Card::RayOfCommand])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[TUSK, Card::RayOfCommand])
            .actions(&[
                ME.activates(TUSK, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, ART),
                stack(1),
                THEM.casts(Card::RayOfCommand),
                THEM.targets(WEE),
                Resolve,
                THEM.counters(WEE, CounterKind::PlusOne, 1),
                THEM.pt(WEE, 1, 2),
            ]),
    ];
}
