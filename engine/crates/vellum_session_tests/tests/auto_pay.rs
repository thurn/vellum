//! Payments the smart stops make without asking, where what the table marks before a cast is
//! what the cast taps: mana floated before the cast spent first, and a convoke cost that
//! every creature able to convoke must pay. Also the lands that pay what convoke leaves.

use crate::play::{Play, cards};

use vellum_cards::CARDS;
use vellum_cards::names::{
    CHART_A_COURSE, DARK_MATTER_MANIPULATOR, GRIZZLY_BEARS, HAUNTED_FENGRAF, ISLAND, ORNITHOPTER,
    PLAINS, STITCHERS_SUPPLIER, VENERATED_LOXODON, WATCHWOLF,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Side, ZoneName};
use vellum_session::replay::Entry;
use vellum_session::save::Kind as SavedKind;

/// Whether the session answered a decision of `kind` itself in the log from `from` on.
fn answered_itself(play: &Play, from: usize, kind: SavedKind) -> bool {
    play.game.replay().log[from..].iter().any(
        |entry| matches!(entry, Entry::Auto(c) if c.what.as_ref().is_some_and(|w| w.kind == kind)),
    )
}

/// How many of the human's permanents named `name` are tapped.
fn tapped(play: &Play, name: &str) -> usize {
    (play.named(name, ZoneName::Battlefield, Side::YOU).iter())
        .filter(|&&slot| play.object(slot).tapped)
        .count()
}

/// The bug report's game from `relative`, replayed to its end less the entries after its last
/// `Entry::Choice` and `drop` choices more, with the random agent answering for the opponent
/// from there.
fn reported(relative: &str, drop: usize) -> Play {
    let _ = vellum_test_files::read_to_string(relative).expect("the replay fixture");
    let path = vellum_test_files::root()
        .expect("a checkout")
        .join(relative);
    let mut file = vellum_session::ReplayFile::load(&path, &CARDS).unwrap();
    for _ in 0..drop {
        while !matches!(file.log.pop(), Some(Entry::Choice(_))) {}
    }
    for (_, agent) in &mut file.agents {
        "random".clone_into(agent);
    }
    let (game, view) =
        vellum_session::Game::from_replay(&CARDS, &file, vellum_session::SessionId(1)).unwrap();
    Play { game, view }
}

#[test]
fn converge_keeps_the_choice_of_colors_and_allows_cancel() {
    use vellum_cards::names::{GOLD_MYR, PRISMATIC_ENDING};
    use vellum_session::prompt::Click;

    let board = Scenario::new("Choose which colors to spend on a spell")
        .at(3, P0, TurnStep::PrecombatMain)
        // Keep priority after resolution so the recording ends before untapping.
        .hand(P0, &[PRISMATIC_ENDING, ISLAND])
        .battlefield(P0, &[PLAINS, PLAINS, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS, GOLD_MYR])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6]);
    let cast = |play: &mut Play| {
        play.on(play.named(PRISMATIC_ENDING, ZoneName::Hand, Side::YOU)[0]);
        play.click(Click::Number { n: 1, on: None });
        play.press(ButtonId::Confirm);
        play.on(play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::OPPONENT)[0]);
        assert!(
            play.decision().prompt.is(Purpose::Mana),
            "{}",
            play.prompt()
        );
    };
    for auto in [true, false] {
        let mut play = Play::scenario(&board);
        cast(&mut play);
        let plains = play.named(PLAINS, ZoneName::Battlefield, Side::YOU);
        play.on(plains[0]);
        assert!(play.prompt().contains("cancel[Cancel]"));
        play.view = play.game.cancel().unwrap();
        assert!(play.view.stack.is_empty());
        assert_eq!(tapped(&play, PLAINS), 0);
        cast(&mut play);
        if auto {
            play.press(ButtonId::Auto);
        } else {
            play.on(plains[0]);
            play.on(plains[1]);
        }
        assert_eq!(tapped(&play, ISLAND), usize::from(auto));
        assert_eq!(tapped(&play, PLAINS), if auto { 1 } else { 2 });
        let zone = if auto {
            ZoneName::Exile
        } else {
            ZoneName::Battlefield
        };
        assert_eq!(play.named(GRIZZLY_BEARS, zone, Side::OPPONENT).len(), 1);
    }
}

/// Chart a Course, {1}{U}, with Haunted Fengraf and three Islands.
const FLOATED: Scenario = Scenario::new("floated mana")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[CHART_A_COURSE])
    .permanents(
        P0,
        &[
            Permanent::new(HAUNTED_FENGRAF),
            Permanent::new(ISLAND),
            Permanent::new(ISLAND),
            Permanent::new(ISLAND),
        ],
    )
    .library(P0, &[ISLAND; 6])
    .library(P1, &[ISLAND; 6]);

/// With {C} floated from Haunted Fengraf, the smart stops pay {1}{U} with the {C} and one
/// Island, as Arena's Auto Pay spends floating mana first.
#[test]
fn smart_stops_spend_floated_mana_first() {
    let mut play = Play::scenario(&FLOATED);
    let fengraf = play.named(HAUNTED_FENGRAF, ZoneName::Battlefield, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Mana { slot, .. } if *slot == fengraf));
    let from = play.game.replay().log.len();
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert!(
        answered_itself(&play, from, SavedKind::PaymentPlan),
        "the plan is the session's answer: {}",
        play.prompt()
    );
    assert_eq!(tapped(&play, ISLAND), 1, "the floated {{C}} pays the {{1}}");
}

/// A bug report: the player tapped Haunted Fengraf for {C} and cast Chart a Course with five
/// Islands untapped. The cast preview marked one Island, but the cast stopped at a
/// "Pay {1}{U}." prompt and tapped nothing, because the session asked about any payment made
/// with mana floating. The cast now taps the one Island it marked.
#[test]
fn the_reported_chart_a_course_taps_the_island_it_marked() {
    let relative =
        "engine/crates/vellum_session_tests/tests/replays/floated_mana_pays_without_asking.json";
    let mut play = reported(relative, 1);
    let before = tapped(&play, ISLAND);
    let from = play.game.replay().log.len();
    let chart = play.named(CHART_A_COURSE, ZoneName::Hand, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == chart));
    assert!(
        !play.decision().prompt.is(Purpose::Mana),
        "no payment prompt: {}",
        play.prompt()
    );
    assert!(answered_itself(&play, from, SavedKind::PaymentPlan));
    assert_eq!(tapped(&play, ISLAND), before + 1);
}

/// A bug report: casting Hogaak, Arisen Necropolis, which no mana may pay for, with Dark
/// Matter Manipulator and Stitcher's Supplier the only creatures to convoke its
/// {B/G}{B/G}, marked both creatures before the cast, then asked "Tap creatures to Convoke".
/// Both must be tapped to pay it, so the cast now taps them without asking.
#[test]
fn the_reported_hogaak_convokes_the_creatures_it_marked() {
    let relative =
        "engine/crates/vellum_session_tests/tests/replays/forced_convoke_pays_without_asking.json";
    let mut play = reported(relative, 1);
    let from = play.game.replay().log.len();
    // The last card delved, as the player picked it.
    play.follow(|c| matches!(c, Candidate::Object { .. }));
    assert!(
        !play.decision().prompt.is(Purpose::Convoke),
        "no convoke prompt: {}",
        play.prompt()
    );
    assert!(answered_itself(&play, from, SavedKind::ManaPayment));
    assert_eq!(tapped(&play, DARK_MATTER_MANIPULATOR), 1);
    assert_eq!(tapped(&play, STITCHERS_SUPPLIER), 1);
}

/// Venerated Loxodon, {4}{W}, with three creatures to convoke and two Plains: mana alone
/// cannot pay the cost, so the first pick offers no way to stop.
const CONVOKE_THEN_MANA: Scenario = Scenario::new("convoke then mana")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[VENERATED_LOXODON])
    .permanents(
        P0,
        &[
            Permanent::new(ORNITHOPTER),
            Permanent::new(GRIZZLY_BEARS),
            Permanent::new(WATCHWOLF),
            Permanent::new(PLAINS),
            Permanent::new(PLAINS),
        ],
    )
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// Once the creatures tapped to convoke leave what the lands can pay, the lands are
/// suggested and Auto Pay finishes the cast. Watchwolf pays the white symbol, leaving
/// two generic mana. The prompt used to find no way for mana to pay
/// the rest, because the first pick offered none, and so left no button to press.
#[test]
fn lands_pay_what_convoke_leaves() {
    let mut play = Play::scenario(&CONVOKE_THEN_MANA);
    let loxodon = play.named(VENERATED_LOXODON, ZoneName::Hand, Side::YOU)[0];
    assert_eq!(play.on(loxodon), None, "the cast opens the convoke prompt");
    assert!(play.decision().prompt.is(Purpose::Convoke));
    let mut last = None;
    for name in [GRIZZLY_BEARS, WATCHWOLF, ORNITHOPTER] {
        let creature = play.named(name, ZoneName::Battlefield, Side::YOU)[0];
        last = play.on(creature);
    }
    let plains = play.named(PLAINS, ZoneName::Battlefield, Side::YOU);
    assert_eq!(
        last.as_deref(),
        Some(
            format!(
                "pay convoke: Tap creatures to Convoke\n\
                 pay {{4}}{{W}}, {{2}} left\n\
                 suggested {}\n\
                 paying {}\n\
                 auto[Auto Pay]* cancel[Cancel]\n",
                cards(&plains),
                cards(&[
                    play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::YOU)[0],
                    play.named(ORNITHOPTER, ZoneName::Battlefield, Side::YOU)[0],
                    play.named(WATCHWOLF, ZoneName::Battlefield, Side::YOU)[0],
                ]),
            )
            .as_str()
        )
    );
    assert_eq!(play.press(ButtonId::Auto), None, "Auto Pay answers");
    // Loxodon was cast and resolved: its enters ability put a counter on each creature that
    // convoked it.
    assert_eq!(
        play.named(VENERATED_LOXODON, ZoneName::Battlefield, Side::YOU)
            .len(),
        1
    );
    for name in [GRIZZLY_BEARS, WATCHWOLF, ORNITHOPTER] {
        let creature = play.named(name, ZoneName::Battlefield, Side::YOU)[0];
        let counters: i64 = (play.object(creature).counters.iter())
            .map(|c| c.count)
            .sum();
        assert_eq!(counters, 1, "{name} has a +1/+1 counter");
    }
}

/// All three creatures must convoke, so Auto Pay can't finish the cast at first. Cancel gives
/// a player who would rather keep a creature untapped a way out, before a pick or after one.
#[test]
fn a_convoke_payment_can_be_cancelled() {
    for picks in [&[][..], &[WATCHWOLF]] {
        let mut play = Play::scenario(&CONVOKE_THEN_MANA);
        let loxodon = play.named(VENERATED_LOXODON, ZoneName::Hand, Side::YOU)[0];
        assert_eq!(play.on(loxodon), None, "the cast opens the convoke prompt");
        for name in picks {
            let creature = play.named(name, ZoneName::Battlefield, Side::YOU)[0];
            play.on(creature);
        }
        let mut buttons = play.decision().prompt.buttons.iter();
        assert!(buttons.any(|button| button.id == ButtonId::Cancel));
        play.view = play.game.cancel().expect("the cast can be taken back");
        let held = play.named(VENERATED_LOXODON, ZoneName::Hand, Side::YOU);
        assert_eq!(held.len(), 1, "the spell is back in hand");
        assert_eq!(tapped(&play, WATCHWOLF), 0);
    }
}

#[test]
fn cancelling_mana_payment_untaps_the_source_and_restores_priority() {
    use vellum_cards::names::ENVOY_OF_THE_ANCESTORS as ENVOY;
    use vellum_session::StopsSetting;

    let board = Scenario::new("A player takes back outlast before paying for it")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[ENVOY, PLAINS])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6]);
    let stops = StopsSetting {
        auto_tap: false,
        ..StopsSetting::SMART
    };
    let mut play = Play::with(&board, None, stops);
    let envoy = play.named(ENVOY, ZoneName::Battlefield, Side::YOU)[0];
    play.on(envoy);
    let prompt = &play.decision().prompt;
    assert!(prompt.is(Purpose::Mana));
    assert!(
        prompt
            .buttons
            .iter()
            .any(|button| button.id == ButtonId::Cancel && button.enabled)
    );
    assert_eq!(tapped(&play, ENVOY), 1);
    play.view = play.game.cancel().unwrap();
    assert!(play.decision().prompt.is(Purpose::Priority));
    assert!(play.view.stack.is_empty());
    assert_eq!(tapped(&play, ENVOY), 0);
    assert_eq!(tapped(&play, PLAINS), 0);
}

/// A new white token and a green-white creature pay both white symbols. The
/// other three creatures can still contribute, leaving one mana for Auto Pay.
#[test]
fn convoke_counts_colored_picks_and_keeps_them_for_auto_pay() {
    use vellum_cards::names::{DELVER_OF_SECRETS, TRIPLICATE_SPIRITS};

    const SPIRIT: &str = "Spirit Token";
    const BOARD: Scenario = Scenario::new("convoke both white symbols")
        .at(3, P0, TurnStep::PrecombatMain)
        // Keep a land play available so we see the taps before the next untap step.
        .hand(P0, &[TRIPLICATE_SPIRITS, PLAINS])
        .permanents(
            P0,
            &[
                Permanent::token(SPIRIT).sick(),
                Permanent::new(WATCHWOLF),
                Permanent::new(DELVER_OF_SECRETS).transformed(),
                Permanent::new(ORNITHOPTER),
                Permanent::new(GRIZZLY_BEARS),
                Permanent::new(PLAINS),
            ],
        )
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6]);
    let mut play = Play::scenario(&BOARD);
    let spell = play.named(TRIPLICATE_SPIRITS, ZoneName::Hand, Side::YOU)[0];
    assert_eq!(play.on(spell), None);
    assert!(play.decision().prompt.is(Purpose::Convoke));
    for (name, left) in [
        (SPIRIT, "{4}{W}"),
        (WATCHWOLF, "{4}"),
        ("Insectile Aberration", "{3}"),
        (ORNITHOPTER, "{2}"),
        (GRIZZLY_BEARS, "{1}"),
    ] {
        let creature = play.named(name, ZoneName::Battlefield, Side::YOU)[0];
        let prompt = play.on(creature).expect("the land still has to pay");
        assert!(
            prompt.contains(&format!(", {left} left")),
            "{name}: {prompt}"
        );
        let watching = play.game.opponent_view();
        assert!(matches!(
            watching.status,
            vellum_session::Status::WaitingForHuman
        ));
        assert_eq!(watching.stack.len(), 1);
        assert!(watching.objects.iter().all(|object| !object.tapped));
    }
    assert_eq!(play.press(ButtonId::Auto), None);
    assert_eq!(tapped(&play, PLAINS), 1);
    assert_eq!(tapped(&play, SPIRIT), 1);
    let spirits = play.named(SPIRIT, ZoneName::Battlefield, Side::YOU);
    assert_eq!(
        spirits.iter().map(|&id| play.object(id).count).sum::<u64>(),
        4
    );
}

#[test]
fn cancelling_a_clue_payment_keeps_the_token_and_both_lands_untapped() {
    use vellum_cards::names::MAGNIFYING_GLASS;
    use vellum_cards::tokens::CLUE_TOKEN;
    use vellum_session::StopsSetting;

    const CLUE: Scenario = Scenario::new("Pay for a Clue by hand")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND; 2])
        .permanents(
            P0,
            &[
                Permanent::new(MAGNIFYING_GLASS).tapped(),
                Permanent::token(CLUE_TOKEN),
            ],
        )
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6]);
    let stops = StopsSetting {
        auto_tap: false,
        ..StopsSetting::SMART
    };
    let mut play = Play::with(&CLUE, None, stops);
    let clue = play.named(CLUE_TOKEN, ZoneName::Battlefield, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Activate { slot, .. } if *slot == clue));
    assert!(play.decision().prompt.is(Purpose::Mana));
    let island = play.named(ISLAND, ZoneName::Battlefield, Side::YOU)[0];
    let partial = play.on(island).expect("one Island cannot pay {2}");
    assert!(partial.contains("cancel[Cancel]"), "{partial}");
    play.view = play.game.cancel().expect("the Clue is still unpaid");
    assert_eq!(
        play.named(CLUE_TOKEN, ZoneName::Battlefield, Side::YOU),
        [clue]
    );
    assert_eq!(tapped(&play, ISLAND), 0);
    assert!(play.view.stack.is_empty());
    assert!(play.named(PLAINS, ZoneName::Hand, Side::YOU).is_empty());
}

/// Recorded frames cannot answer a new click or check which seats can submit it.
/// Cancel a partial payment, then pay for the same token and watch it turn over.
#[test]
fn only_the_incubators_controller_can_pay_to_transform_it() {
    use crate::shortcuts::recorded_among;
    use vellum_cards::names::CHROME_HOST_SEEDSHARK;
    use vellum_cards::tokens::INCUBATOR_TOKEN;
    use vellum_engine::state::CounterKind;
    use vellum_scenario::{P2, P3};
    use vellum_session::StopsSetting;
    use vellum_session::protocol::Status;

    const BOARD: Scenario = Scenario::new("An Incubator with two counters and two untapped lands")
        .seats(4)
        .at(3, P0, TurnStep::Upkeep)
        .library(P0, &[PLAINS; 3])
        .battlefield(P0, &[CHROME_HOST_SEEDSHARK, ISLAND, ISLAND])
        .hand(P0, &[PLAINS])
        .permanents(
            P0,
            &[Permanent::token(INCUBATOR_TOKEN).counters(CounterKind::PlusOne, 2)],
        );
    let (game, view) = recorded_among(&BOARD, &[0], &[], |_| true);
    let mut play = Play { game, view };
    play.view = play
        .game
        .set_stops(StopsSetting {
            auto_tap: false,
            ..StopsSetting::SMART
        })
        .unwrap();
    let token = play.named(INCUBATOR_TOKEN, ZoneName::Battlefield, Side::YOU)[0];
    let lands = play.named(ISLAND, ZoneName::Battlefield, Side::YOU);
    play.on(token);
    assert!(
        play.decision().prompt.is(Purpose::Mana),
        "{}",
        play.prompt()
    );
    let open = play.game.open().unwrap();
    for seat in [P1, P2, P3] {
        assert!(open.by(seat).is_err());
        assert!(!matches!(
            play.game.view_for(seat).status,
            Status::Deciding { .. }
        ));
    }
    let partial = play.on(lands[0]).expect("one Island cannot pay {2}");
    assert!(partial.contains("cancel[Cancel]"), "{partial}");
    play.view = play.game.cancel().unwrap();
    assert_eq!(play.object(token).name.as_deref(), Some(INCUBATOR_TOKEN));
    assert_eq!(tapped(&play, ISLAND), 0);
    assert!(play.view.stack.is_empty());

    play.on(token);
    play.on(lands[0]);
    play.on(lands[1]);
    assert_eq!(tapped(&play, ISLAND), 2);
    for seat in [P0, P1, P2, P3] {
        let view = play.game.view_for(seat);
        let shown = view.objects.iter().find(|o| o.slot == token).unwrap();
        assert!(shown.transformed);
        assert_eq!(shown.other_face.as_deref(), Some(INCUBATOR_TOKEN));
        assert_eq!(shown.counters[0].count, 2);
    }
}

/// A recording stops at priority. Only the session can answer both clicks on a Clue
/// that is also Equipment and show the other seat what the second payment drew.
#[test]
fn a_clue_can_be_equipped_then_sacrificed_for_a_private_draw() {
    use vellum_cards::names::KNIFE;

    const BOARD: Scenario = Scenario::new("Equip and then sacrifice the same Clue")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[KNIFE, GRIZZLY_BEARS, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::scenario(&BOARD);
    let knife = play.named(KNIFE, ZoneName::Battlefield, Side::YOU)[0];
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::YOU)[0];
    let ways = |play: &mut Play| {
        play.on(knife).expect("a click offers sacrifice and equip");
        let prompt = &play.decision().prompt;
        assert!(prompt.is(Purpose::Act));
        let [draw, equip, cancel] = prompt.buttons.as_slice() else {
            panic!("expected the two printed abilities and Cancel");
        };
        assert!(draw.enabled && equip.enabled);
        assert_eq!(cancel.id, ButtonId::Decline);
        [draw.id, equip.id]
    };
    let [_, equip] = ways(&mut play);
    play.press(equip);
    play.on(bears);
    assert_eq!(play.object(knife).attached_to, Some(bears));
    assert_eq!(tapped(&play, ISLAND), 2);

    let [sacrifice, _] = ways(&mut play);
    play.press(sacrifice);
    assert_eq!(tapped(&play, ISLAND), 4);
    assert_eq!(play.named(KNIFE, ZoneName::Graveyard, Side::YOU), [knife]);
    assert_eq!(play.named(PLAINS, ZoneName::Hand, Side::YOU).len(), 1);
    let other = play.game.view_for(P1);
    let mut hand = other.objects.iter().filter(|o| o.zone == ZoneName::Hand);
    assert!(hand.next().expect("one card back").name.is_none());
    assert!(hand.next().is_none());
}
