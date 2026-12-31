//! Sticker kicker given to creature spells ([CR 702.33h]): a payment, a ticket and a sticker for each
//! permanent that gives it, what sees the spell kicked, and where the sticker goes with it.
//!
//! [CR 702.33h]: https://yawgatog.com/resources/magic-rules/#R70233h

use vellum_card::{Castings, CounterKind, FaceIx, SheetId, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve, THEM, stack};

use crate::{names, props};

const PICKER: &str = names::WICKER_PICKER;
const BEARS: &str = props::GREEN_CREATURE.card;
/// {2}{G}, kicker {B}: "When this creature enters, if it was kicked, creatures you control gain
/// menace until end of turn."
const BADGER: &str = names::BOG_BADGER;
/// "Whenever you cast a kicked spell, create a 2/2 blue Drake creature token with flying."
const ROOST: &str = names::ROOST_OF_DRAKES;
/// "{T}: Add {G}{G}. Spend this mana only to cast kicked spells."
const DRUID: &str = names::ELFHAME_DRUID;
const TAKER: &str = names::HOSTAGE_TAKER;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const REANIMATE: &str = names::REANIMATE;
const MASK: &str = names::ILLUSIONARY_MASK;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;

/// "Eldrazi Guacamole Tightrope": its powers and toughnesses are 1/4 for two tickets and 5/3 for
/// three.
const FIRST: &[SheetId] = &[SheetId::new(1)];
/// The place of the first picture among a sheet's stickers.
const ART: u8 = 3;
/// The places of the powers and toughnesses.
const SIZES: [u8; 2] = [8, 9];

const fn tickets(count: u8) -> Counters {
    Counters {
        kind: CounterKind::Ticket,
        count,
    }
}

/// The card these scenarios are about.
pub const BY_CARD: &[(&str, &[Scenario])] = &[(PICKER, SCENARIOS)];

/// `ME` casts `card` and pays the costs at `costs`, counting those it prints first.
const fn casts_with(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Sticker kicker ([CR 702.33h]): "'Sticker kicker [cost]' means 'Kicker [cost]' and 'As an
/// additional cost to cast this spell, if it's kicked, you get a ticket counter and you may put a
/// sticker on this spell.'"
///
/// [CR 702.33h]: https://yawgatog.com/resources/magic-rules/#R70233h
const SCENARIOS: &[Scenario] = &[
    Scenario::new("each of two Wicker Pickers is paid for, with a ticket and a sticker each time")
        .hand(P0, &[BEARS])
        .battlefield(P0, &[PICKER, PICKER, FOREST, FOREST, FOREST, FOREST])
        .sticker_sheets(P0, FIRST)
        .actions(&[
            casts_with(BEARS, Castings::only(0).with(1)),
            ME.puts_sticker(0, ART),
            ME.player_counters(CounterKind::Ticket, 2),
            ME.puts_sticker(0, SIZES[0]),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.tapped(FOREST, 4),
            stack(1),
            Resolve,
            ME.pt(BEARS, 1, 4),
        ]),
    Scenario::new("a spell can be kicked for its ticket alone")
        .hand(P0, &[BEARS])
        .battlefield(P0, &[PICKER, FOREST, FOREST, FOREST])
        .sticker_sheets(P0, FIRST)
        .actions(&[
            casts_with(BEARS, Castings::only(0)),
            ME.puts_no_sticker(),
            ME.player_counters(CounterKind::Ticket, 1),
            Resolve,
            ME.pt(BEARS, 2, 2),
        ]),
    // See CR 702.33e: the enters ability is linked to the printed kicker.
    Scenario::new("sticker kicker is a kicker for other cards and not for the spell's own ability")
        .interaction(&[BADGER, ROOST])
        .hand(P0, &[BADGER])
        .battlefield(P0, &[PICKER, ROOST, FOREST, FOREST, FOREST, SWAMP])
        .actions(&[
            casts_with(BADGER, Castings::only(1)),
            stack(2),
            Resolve,
            ME.controls("Drake Token", 1),
            Resolve,
            stack(0),
            ME.controls(BADGER, 1),
        ]),
    Scenario::new("a spell pays its own kicker beside sticker kicker")
        .interaction(&[BADGER, ROOST])
        .hand(P0, &[BADGER])
        .battlefield(P0, &[PICKER, ROOST, FOREST, FOREST, FOREST, FOREST, SWAMP])
        .actions(&[
            casts_with(BADGER, Castings::only(0).with(1)),
            stack(2),
            Resolve,
            ME.controls("Drake Token", 1),
            Resolve,
            stack(1),
            ME.player_counters(CounterKind::Ticket, 1),
        ]),
    Scenario::new("mana for kicked spells alone pays for a spell with sticker kicker")
        .interaction(&[DRUID])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[PICKER, DRUID, FOREST])
        .actions(&[
            casts_with(BEARS, Castings::only(0)),
            ME.player_counters(CounterKind::Ticket, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    // See CR 123.5: "Stickers are retained as that object moves to a public zone".
    Scenario::new("a countered spell takes its sticker to the graveyard and back")
        .interaction(&[REANIMATE])
        .hand(P0, &[BEARS, REANIMATE])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P0, &[PICKER, FOREST, FOREST, FOREST, SWAMP])
        .battlefield(P1, &[ISLAND, ISLAND])
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, FIRST)
        .actions(&[
            casts_with(BEARS, Castings::only(0)),
            ME.puts_sticker(0, SIZES[1]),
            // Neither player can answer it, so both pass and it resolves.
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.casts(REANIMATE),
            Resolve,
            ME.pt(BEARS, 5, 3),
        ]),
    // See CR 123.3b: "A player can't put a sticker on an object that they don't own."
    Scenario::new("a spell its caster doesn't own gives the ticket and takes no sticker")
        .interaction(&[TAKER])
        .hand(P0, &[TAKER])
        .battlefield(
            P0,
            &[PICKER, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .battlefield(P1, &[BEARS])
        .sticker_sheets(P0, FIRST)
        .actions(&[
            ME.casts(TAKER),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            casts_with(BEARS, Castings::only(0)),
            ME.player_counters(CounterKind::Ticket, 1),
            stack(1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.pt(BEARS, 2, 2),
        ]),
    // See CR 708.4: a face-down spell is a 2/2 creature spell. Its mana cost isn't paid, and the
    // additional cost is.
    Scenario::new("a card cast face down during a resolution can be kicked with sticker kicker")
        .interaction(&[MASK])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[PICKER, MASK, FOREST, FOREST, FOREST])
        .actions(&[
            ME.activates(MASK, 0),
            ME.x(2),
            Resolve,
            ME.answers(
                DecisionKind::CastOffer,
                Pick::Cast {
                    card: BEARS,
                    face: FaceIx::DOWN,
                    costs: Castings::only(0),
                },
            ),
            ME.tapped(FOREST, 3),
            ME.player_counters(CounterKind::Ticket, 1),
            stack(1),
            Resolve,
            ME.face_down(BEARS, 1),
        ]),
];
