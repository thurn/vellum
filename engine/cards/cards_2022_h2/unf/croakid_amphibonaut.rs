// Generated from the card store by `just card header`: notes go below the end marker.
//! Croakid Amphibonaut {4}{U}
//! Creature — Frog Guest, 4/3
//!
//! This creature has flying as long as you control a stickered permanent.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CroakidAmphibonaut
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Stickered(None),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Eldrazi Guacamole Tightrope": name stickers are slots 0 to 2, art stickers 3 to 5, and
    /// slot 8 is a 1/4 power and toughness sticker for two tickets.
    const SHEETS: &[SheetId] = &[SheetId::new(1)];
    const BEARS: &str = Card::GrizzlyBears;
    /// Its only ability targets a creature with flying, so it is offered only while Croakid
    /// Amphibonaut flies.
    const CATAPULT: &str = Card::GrapeshotCatapult;
    const SUPPORT: &[&str] = &[CATAPULT, Card::TuskAndWhiskers];
    /// Tusk and Whiskers places a sticker of any kind, and the rest is what the checks need.
    const BOARD: &[&str] = &[
        Card::CroakidAmphibonaut,
        CATAPULT,
        Card::TuskAndWhiskers,
        BEARS,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Plains,
        Card::Island,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a name sticker on itself gives it flying")
            .battlefield(P0, BOARD)
            .sticker_sheets(P0, SHEETS)
            .interaction(SUPPORT)
            .actions(&[
                ME.can_activate(CATAPULT, false),
                ME.activates(Card::TuskAndWhiskers, 1),
                Resolve,
                ME.picks_up_to(Card::CroakidAmphibonaut),
                ME.puts_sticker(0, 0),
                ME.puts_words_after(0),
                ME.can_activate(CATAPULT, true),
            ]),
        Scenario::new("a power and toughness sticker on another permanent gives it flying")
            .battlefield(P0, BOARD)
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Ticket,
                    count: 1,
                }],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(SUPPORT)
            .actions(&[
                ME.activates(Card::TuskAndWhiskers, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 8),
                ME.pt(BEARS, 1, 4),
                ME.can_activate(CATAPULT, true),
            ]),
        Scenario::new("it stops flying when another player takes the stickered creature")
            .battlefield(P0, BOARD)
            // The land in hand keeps their priority on their own turn once Croakid lands.
            .hand(P0, &[Card::Forest])
            .hand(P1, &[Card::RayOfCommand])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[CATAPULT, Card::TuskAndWhiskers, Card::RayOfCommand])
            .actions(&[
                ME.activates(Card::TuskAndWhiskers, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.can_activate(CATAPULT, true),
                ME.passes(),
                THEM.casts(Card::RayOfCommand),
                THEM.targets(BEARS),
                Resolve,
                ME.can_activate(CATAPULT, false),
            ]),
        Scenario::new("a creature that dies and returns from the graveyard keeps its sticker")
            .battlefield(P0, BOARD)
            .hand(P0, &[Card::Murder, Card::Zombify])
            .sticker_sheets(P0, SHEETS)
            .interaction(&[CATAPULT, Card::TuskAndWhiskers, Card::Murder, Card::Zombify])
            .actions(&[
                ME.activates(Card::TuskAndWhiskers, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.casts(Card::Murder),
                ME.targets(BEARS),
                Resolve,
                ME.can_activate(CATAPULT, false),
                ME.casts(Card::Zombify),
                Resolve,
                ME.can_activate(CATAPULT, true),
            ]),
        Scenario::new("a creature returned to hand and cast again has lost its sticker")
            .battlefield(P0, BOARD)
            .hand(P0, &[Card::Unsummon])
            .sticker_sheets(P0, SHEETS)
            .interaction(&[CATAPULT, Card::TuskAndWhiskers, Card::Unsummon])
            .actions(&[
                ME.activates(Card::TuskAndWhiskers, 1),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.casts(Card::Unsummon),
                ME.targets(BEARS),
                Resolve,
                ME.can_activate(CATAPULT, false),
                ME.casts(BEARS),
                Resolve,
                ME.can_activate(CATAPULT, false),
            ]),
        Scenario::new("another player's stickered permanent doesn't give it flying")
            .seats(3)
            .at(1, P1, TurnStep::PrecombatMain)
            // The instant in hand gives them priority on another player's turn to check.
            .hand(P0, &[Card::Unsummon])
            .battlefield(P0, &[Card::CroakidAmphibonaut, CATAPULT, Card::Island])
            .hand(P1, &[Card::ProficientPyrodancer])
            .battlefield(P1, &[BEARS, Card::Mountain, Card::Mountain, Card::Mountain])
            .sticker_sheets(P1, SHEETS)
            .interaction(&[CATAPULT, Card::ProficientPyrodancer, Card::Unsummon])
            .actions(&[
                THEM.casts(Card::ProficientPyrodancer),
                Resolve,
                Resolve,
                THEM.picks_up_to(BEARS),
                THEM.puts_sticker(0, 3),
                ME.can_activate(CATAPULT, false),
            ]),
    ];
}
