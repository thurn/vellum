// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguine Sipper {1}{W}
//! Creature — Vampire Guest, 3/1
//!
//! This creature has lifelink as long as you control a stickered permanent.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanguineSipper
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                Filter::Stickered(None),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_card::Seat;

    /// "Eldrazi Guacamole Tightrope": slot 0 is a name sticker, 3 an art sticker, and 8 a 1/4
    /// power and toughness sticker for two tickets.
    const SHEETS: &[SheetId] = &[SheetId::new(1)];
    const SIPPER: &str = Card::SanguineSipper;
    /// Puts a ticket on its controller, then a sticker on a nonland permanent they own.
    const TUSK: &str = Card::TuskAndWhiskers;
    const BEARS: &str = Card::GrizzlyBears;
    /// Puts an art sticker on a nonland permanent its controller owns as it enters, with no ticket.
    const DANCER: &str = Card::ProficientPyrodancer;
    /// Sanguine Sipper, the sticker source, a creature to sticker and lands for a few spells.
    const LANDS: &[&str] = &[
        SIPPER,
        TUSK,
        BEARS,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Plains,
        Card::Plains,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Mountain,
        Card::Island,
    ];

    const fn attacks(attacker: Player, defender: Seat) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player { player: defender },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a name sticker on another creature gives lifelink")
            .interaction(&[TUSK])
            .battlefield(P0, LANDS)
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.activates(TUSK, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 0),
                ME.puts_words_after(0),
                ME.attacks_with(SIPPER),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(23),
                THEM.life(17),
            ]),
        Scenario::new("an art sticker on Sanguine Sipper itself gives it lifelink")
            .interaction(&[TUSK])
            .battlefield(P0, LANDS)
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.activates(TUSK, 1),
                Resolve,
                ME.picks_up_to(SIPPER),
                ME.puts_sticker(0, 3),
                ME.attacks_with(SIPPER),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(23),
                THEM.life(17),
            ]),
        Scenario::new("a power and toughness sticker on another creature gives lifelink")
            .interaction(&[TUSK])
            .battlefield(P0, LANDS)
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Ticket,
                    count: 1,
                }],
            )
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.activates(TUSK, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 8),
                ME.pt(BEARS, 1, 4),
                ME.attacks_with(SIPPER),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(23),
                THEM.life(17),
            ]),
        Scenario::new("another player's stickered permanent gives no lifelink")
            .interaction(&[DANCER])
            .seats(3)
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SIPPER])
            .hand(P1, &[DANCER])
            .battlefield(P1, &[BEARS, Card::Mountain, Card::Mountain, Card::Mountain])
            .sticker_sheets(P1, SHEETS)
            .actions(&[
                THEM.casts(DANCER),
                Resolve,
                Resolve,
                THEM.picks_up_to(BEARS),
                THEM.puts_sticker(0, 3),
                THEM.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(3, TurnStep::PrecombatMain),
                ME.passes(),
                ME.attacks_with(SIPPER),
                attacks(ME, P2),
                advance_to(3, TurnStep::EndOfCombat),
                ME.life(20),
                Player(P2).life(17),
            ]),
        Scenario::new("lifelink ends when another player takes the only stickered permanent")
            .interaction(&[TUSK, Card::ActOfTreason])
            .battlefield(P0, LANDS)
            .hand(P1, &[Card::ActOfTreason])
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.activates(TUSK, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::ActOfTreason),
                THEM.targets(BEARS),
                Resolve,
                THEM.passes(),
                THEM.attacks_with(BEARS),
                ME.chooses(DecisionKind::Blocker, SIPPER),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
            ]),
        Scenario::new("lifelink ends when the only stickered permanent dies")
            .interaction(&[TUSK, Card::LightningBolt])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P0, LANDS)
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.activates(TUSK, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.casts(Card::LightningBolt),
                ME.targets(BEARS),
                Resolve,
                ME.passes(),
                ME.attacks_with(SIPPER),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(20),
                THEM.life(17),
            ]),
        Scenario::new("a reanimated creature keeps its sticker and gives lifelink again")
            .interaction(&[TUSK, Card::LightningBolt, Card::Zombify])
            .hand(P0, &[Card::LightningBolt, Card::Zombify])
            .battlefield(P0, LANDS)
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.activates(TUSK, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.casts(Card::LightningBolt),
                ME.targets(BEARS),
                Resolve,
                ME.casts(Card::Zombify),
                Resolve,
                ME.passes(),
                ME.attacks_with(SIPPER),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(23),
                THEM.life(17),
            ]),
        Scenario::new("a creature returned from hand has lost its sticker")
            .interaction(&[TUSK, Card::Unsummon])
            .hand(P0, &[Card::Unsummon])
            .battlefield(P0, LANDS)
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.activates(TUSK, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.casts(Card::Unsummon),
                ME.targets(BEARS),
                Resolve,
                ME.casts(BEARS),
                Resolve,
                ME.passes(),
                ME.attacks_with(SIPPER),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(20),
                THEM.life(17),
            ]),
    ];
}
