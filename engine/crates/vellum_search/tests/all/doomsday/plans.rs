//! The champion's decisions when a pile can win on its next turn.

use super::*;
use vellum_search::ProverStats;

/// Seat 0 with Underground Sea, Underground Sea and Swamp, holding Dark Ritual,
/// Doomsday, and Brainstorm, so the prover builds a pile this turn and cracks it with
/// Brainstorm next turn. Seat 1 controls two Islands and `creatures`, and holds two Islands,
/// shown to seat 0 so every world the plan check deals holds them.
fn pile_against_creatures(creatures: &'static [&'static str]) -> Scenario {
    const LANDS: [&str; 3] = [UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP];
    const HAND: [&str; 3] = [DARK_RITUAL, DOOMSDAY, BRAINSTORM];
    let mut owned = LANDS.to_vec();
    owned.extend(HAND);
    let mut theirs = vec![ISLAND, ISLAND];
    theirs.extend(creatures);
    Scenario::new("Doomsday for next turn against creatures")
        .battlefield(P0, &LANDS)
        .hand(P0, &HAND)
        .library(P0, rest_of(LEGACY_DOOMSDAY, &owned).leak())
        .battlefield(P1, theirs.leak())
        .hand(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20])
}

/// The champion's first play with seat 1's hand revealed in every sampled world.
fn first_play(scenario: &Scenario) -> (Opt<Small>, ProverStats) {
    use vellum_engine::event::Sink;
    use vellum_engine::{Slot, Zone, ZoneKey};
    let (t, mut s) = vellum_scenario::position(&CARDS, scenario).unwrap();
    let held = s.zone(ZoneKey::Of(P1, Zone::Hand));
    for slot in Slot::all().filter(|&slot| held.contains(slot)) {
        s.reveal(&mut Sink::off(), P1, slot);
    }
    let mut x = Scratch::new();
    let Step::Decide(d): Step<Small> = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game is over before it starts");
    };
    assert_eq!(d.decider, P0);
    let settings = goldfish_settings();
    let mut agent = LongSearch::new(&t, settings, 3);
    let choice = agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
    (d.candidates.option(choice).unwrap(), agent.prover_stats())
}

fn adopts_plan(scenario: &Scenario) -> bool {
    first_play(scenario).1.adopted != 0
}

/// The prover answers every opponent decision with a pass, so it proves a pile built this turn
/// and cracked next turn even when the opponent's creatures will attack in between. Doomsday
/// halves seat 0's life from 20 to 10, and two Craw Wurms deal 12 before its turn comes: the
/// plan check plays the opponent's attack and drops the plan. Against Grizzly Bears, whose 2
/// damage leaves it at 8, the plan survives the attack and is adopted.
#[test]
fn the_plan_check_drops_a_pile_the_opponents_attack_kills() {
    assert!(
        adopts_plan(&pile_against_creatures(&[GRIZZLY_BEARS])),
        "dropped a plan that survives the attack, so the test shows nothing"
    );
    assert!(
        !adopts_plan(&pile_against_creatures(&[CRAW_WURM, CRAW_WURM])),
        "adopted a plan whose caster dies to the attack before it wins"
    );
}

/// Winning next turn requires drawing the Oracle and casting it with both blue sources.
/// The other cards in the pile cannot replace a destroyed Underground Sea.
fn two_blue_sources() -> Scenario {
    Scenario::new("Doomsday with just enough blue mana for the Oracle")
        .battlefield(P0, &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP])
        .hand(P0, &[DOOMSDAY])
        .library(
            P0,
            &[
                STREET_WRAITH,
                STREET_WRAITH,
                STREET_WRAITH,
                THASSAS_ORACLE,
                SWAMP,
                SWAMP,
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20])
}

/// The prover finds a win against passes. Once the plan check rejects it,
/// the search must not cast the same spell on its own and lose to decking.
#[test]
fn the_search_holds_doomsday_without_a_surviving_plan() {
    let scenario = two_blue_sources().battlefield(P1, &[ISLAND, ISLAND, WASTELAND]);
    let (play, stats) = first_play(&scenario);
    assert_eq!(stats.proofs, 1);
    assert_eq!(stats.adopted, 0);
    assert_eq!(play, Opt::Pass);
}

/// Wasteland in hand cannot answer Doomsday on the stack, but the opponent
/// can play it and destroy a source before the caster untaps.
#[test]
fn the_plan_check_tries_a_land_and_its_activation() {
    let scenario = two_blue_sources();
    let (play, stats) = first_play(&scenario.hand(P1, &[ISLAND]));
    assert_eq!(stats.adopted, 1);
    assert!(matches!(play, Opt::Cast { .. }));
    let (play, stats) = first_play(&scenario.hand(P1, &[WASTELAND]));
    assert_eq!(stats.proofs, 1);
    assert!(stats.worlds >= 8);
    assert_eq!(stats.adopted, 0);
    assert_eq!(play, Opt::Pass);
}

/// After losing a land and spending the remaining blue mana on Brainstorm,
/// the caster needs to untap to win. One Therapy can take both Oracles before
/// then, even though its caster has never seen the hand.
#[test]
fn the_plan_check_rejects_two_oracles_exposed_to_discard() {
    const POSITION: Scenario = Scenario::new("One draw left after Brainstorm")
        .at(4, P0, TurnStep::PrecombatMain)
        .life(P0, 5)
        .permanents(P0, &[Permanent::new(UNDERGROUND_SEA).tapped()])
        .hand(P0, &[FLOW_STATE, THASSAS_ORACLE, THASSAS_ORACLE, ISLAND])
        .library(P0, &[DOOMSDAY])
        .battlefield(P1, &[SCRUBLAND, GUIDE_OF_SOULS])
        .library(P1, &[ISLAND; 20]);
    assert!(adopts_plan(&POSITION.hand(P1, &[ISLAND])));
    let therapy = POSITION.hand(P1, &[CABAL_THERAPY]);
    let (_, stats) = first_play(&therapy);
    assert_eq!(stats.proofs, 1);
    assert!(stats.worlds >= 8);
    assert_eq!(stats.adopted, 0);

    // Putting the win on top instead keeps it safe through the discard.
    let protected = therapy
        .hand(P0, &[FLOW_STATE, DOOMSDAY, ISLAND])
        .library(P0, &[THASSAS_ORACLE]);
    assert!(adopts_plan(&protected));
}

/// The player on the draw has just resolved Doomsday and played a land. With
/// one Petal the second blue mana has to wait for the next turn.
const AFTER_DOOMSDAY: Scenario = Scenario::new("A known pile against Elvish Reclaimer")
    .at(2, P1, TurnStep::PrecombatMain)
    .life(P1, 9)
    .permanents(
        P1,
        &[
            Permanent::new(UNDERGROUND_SEA).tapped(),
            Permanent::new(LOTUS_PETAL),
        ],
    )
    .hand(P1, &[EDGE_OF_AUTUMN, MISTY_RAINFOREST, UNDERGROUND_SEA])
    .library(
        P1,
        &[
            STREET_WRAITH,
            STREET_WRAITH,
            STREET_WRAITH,
            THASSAS_ORACLE,
            THASSAS_ORACLE,
        ],
    )
    .battlefield(P0, &[YAVIMAYA_CRADLE_OF_GROWTH, ELVISH_RECLAIMER])
    .hand(P0, &[EXPLORATION, YAVIMAYA_CRADLE_OF_GROWTH, WASTELAND])
    .library(P0, &[FOREST; 20]);

/// Cast Exploration, play a second Yavimaya, then play Wasteland and
/// destroy the surviving Yavimaya. All three lands grow the attacker.
fn grow_and_attack(t: &GameTable, s: &State, d: &Decision) -> vellum_engine::Choice {
    use vellum_engine::Choice;
    let mut choices = (0..d.len()).map(Choice::at);
    for name in [EXPLORATION, YAVIMAYA_CRADLE_OF_GROWTH, WASTELAND] {
        for c in choices.clone() {
            let slot = match d.candidates.option(c) {
                Some(Opt::Cast { slot, .. } | Opt::PlayLand(slot) | Opt::Activate { slot, .. }) => {
                    slot
                }
                Some(Opt::Attack { .. }) => return c,
                _ => continue,
            };
            if s.definition_name(t, slot) == name {
                return c;
            }
        }
    }
    choices
        .find(|&c| {
            d.candidates
                .object(c)
                .is_some_and(|slot| s.definition_name(t, slot) == YAVIMAYA_CRADLE_OF_GROWTH)
                || matches!(d.candidates.option(c), Some(Opt::Pass | Opt::Done))
        })
        .unwrap_or(Choice(0))
}

fn win_from_pile(scenario: &Scenario, win_turn: u16) {
    use vellum_engine::{Number, Outcome, Zone, ZoneKey, event::Sink};
    let (t, mut s) = vellum_scenario::position(&CARDS, scenario).unwrap();
    s.set_profile(Profile::SMART);
    s.count_land_played(P1);
    s.look(&mut Sink::off(), P1, s.zone(ZoneKey::Of(P1, Zone::Library)));
    let mut x = Scratch::new();
    let mut settings = goldfish_settings();
    settings.work = 3_000_000;
    let mut agent = LongSearch::<Small>::new(&t, settings, 17);
    let mut at = AgentDecision(0);
    let mut before_attack = None;
    let mut survived = false;
    loop {
        let step = next(&mut s, &t, &mut x, &mut Replay);
        let turn = s.turn().number();
        let life = s.player(P1).life().to_i64();
        assert!(turn <= win_turn);
        if turn == 4 && !survived {
            assert_eq!(Some(life + 3), before_attack);
            survived = true;
        }
        let d = match step {
            Step::Over(outcome) => {
                assert_eq!(outcome, Outcome::Win(P1));
                assert_eq!(turn, win_turn);
                assert_eq!(survived, win_turn == 4);
                assert_eq!(agent.prover_stats().completed, 1);
                assert!(
                    s.battlefield()
                        .iter()
                        .any(|&slot| s.definition_name(&t, slot) == THASSAS_ORACLE)
                );
                return;
            }
            Step::Decide(d) => d,
        };
        let c = if d.decider == P1 {
            let c = agent.choose(observe(&s, &t, &mut x, P1), &d, at);
            if at == AgentDecision(0) {
                assert!(agent.follows_plan(), "{:?}", agent.prover_stats());
            }
            at = at.next();
            c
        } else {
            let c = grow_and_attack(&t, &s, &d);
            if matches!(d.candidates.option(c), Some(Opt::Attack { .. })) {
                assert!(life > 3, "passed at {life} life");
                before_attack = Some(life);
            }
            c
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
}

#[test]
fn the_pile_saves_life_before_a_growing_attacker() {
    win_from_pile(&AFTER_DOOMSDAY, 4);
}

#[test]
fn the_pile_cycles_now_to_win_before_combat() {
    const NOW: Scenario = AFTER_DOOMSDAY.permanents(
        P1,
        &[
            Permanent::new(UNDERGROUND_SEA).tapped(),
            Permanent::new(LOTUS_PETAL),
            Permanent::new(LOTUS_PETAL),
        ],
    );
    win_from_pile(&NOW, 2);
}

/// The hand after tutoring in seed 16. Account for seven spent cards so that
/// the library has 42 cards with all the cyclers and both win triggers available.
fn after_tutoring() -> Scenario {
    const LANDS: [&str; 4] = [
        MISTY_RAINFOREST,
        UNDERGROUND_SEA,
        UNDERGROUND_SEA,
        UNDERCITY_SEWERS,
    ];
    const HAND: [&str; 7] = [
        DOOMSDAY,
        EDGE_OF_AUTUMN,
        FORCE_OF_WILL,
        THOUGHTSEIZE,
        THOUGHTSEIZE,
        DARK_RITUAL,
        BRAINSTORM,
    ];
    const SPENT: [&str; 7] = [
        POLLUTED_DELTA,
        POLLUTED_DELTA,
        PONDER,
        PONDER,
        BRAINSTORM,
        FLOW_STATE,
        PERSONAL_TUTOR,
    ];
    let mut out = HAND.to_vec();
    out.extend(LANDS);
    out.extend(SPENT);
    Scenario::new("Fetch before building the library with ritual mana")
        .at(10, P0, TurnStep::PrecombatMain)
        .life(P0, 18)
        .battlefield(P0, &LANDS)
        .hand(P0, &HAND)
        .graveyard(P0, &SPENT)
        .library(P0, rest_of(LEGACY_DOOMSDAY, &out).leak())
        .library(P1, &[ISLAND; 20])
}

fn challenger(t: &GameTable, seed: u64) -> LongSearch<Small> {
    let mut settings = goldfish_settings();
    settings.work = 3_000_000;
    LongSearch::new(t, settings, seed)
}

#[test]
fn goldfish_keeps_ritual_for_the_pile_and_blue_for_the_win() {
    let scenario = after_tutoring();
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    s.count_land_played(P0);
    let mut agent = challenger(&t, 16);
    let mut x = Scratch::new();
    let mut at = AgentDecision(0);
    let mut plays = Vec::new();
    loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Over(outcome) => {
                assert_eq!(outcome, vellum_engine::Outcome::Win(P0));
                assert_eq!(agent.prover_stats().completed, 1);
                break;
            }
            Step::Decide(d) => d,
        };
        assert_eq!(s.turn().number(), 10, "{plays:?}");
        let obs = observe(&s, &t, &mut x, d.decider);
        let c = if d.decider == P0 {
            let c = agent.choose(obs, &d, at);
            if at == AgentDecision(0) {
                assert!(agent.follows_plan(), "{:?}", agent.prover_stats());
                assert!(agent.prover_stats().worlds > 0);
            }
            if let Some(Opt::Cast { slot, .. } | Opt::Activate { slot, .. }) =
                d.candidates.option(c)
            {
                plays.push(s.definition_name(&t, slot));
            }
            at = at.next();
            c
        } else {
            vellum_search::PassAgent.choose(obs, &d, at)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
    assert!(
        plays.starts_with(&[MISTY_RAINFOREST, DARK_RITUAL, DOOMSDAY]),
        "{plays:?}"
    );
    assert_eq!(plays.last(), Some(&THASSAS_ORACLE), "{plays:?}");
}

/// Three black sources pay for the spell, but only one makes blue mana.
/// Even after drawing through the pile, the player cannot cast the Oracle.
#[test]
fn goldfish_holds_the_pile_spell_without_a_second_blue_source() {
    let scenario = two_blue_sources().battlefield(P0, &[UNDERGROUND_SEA, SWAMP, SWAMP]);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let mut x = Scratch::new();
    let mut agent = challenger(&t, 16);
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("expected priority");
    };
    assert!(d.candidates.options().any(|o| matches!(
        o, Opt::Cast { slot, .. } if s.definition_name(&t, slot) == DOOMSDAY
    )));
    let c = agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
    assert_eq!(agent.prover_stats().attempts, 1);
    assert_eq!(agent.prover_stats().proofs, 0);
    assert_eq!(d.candidates.option(c), Some(Opt::Pass));
}

/// Fix the fetch before asking the champion to plan. It can otherwise
/// fetch a basic Swamp, which Wasteland cannot destroy.
fn before_wasteland(spare_mana: bool) -> (GameTable, State) {
    use vellum_engine::{Slot, Zone, ZoneKey, event::Sink};
    const HAND: [&str; 8] = [
        BRAINSTORM,
        THASSAS_ORACLE,
        FLOW_STATE,
        POLLUTED_DELTA,
        UNDERGROUND_SEA,
        DOOMSDAY,
        DOOMSDAY,
        DARK_RITUAL,
    ];
    let mut library = rest_of(LEGACY_DOOMSDAY, &HAND);
    if !spare_mana {
        library.retain(|&card| !matches!(card, LOTUS_PETAL | LIONS_EYE_DIAMOND));
    }
    let scenario = Scenario::new("Doomsday with the win in hand before Wasteland")
        .at(2, P0, TurnStep::PrecombatMain)
        .hand(P0, &HAND)
        .library(P0, library.leak())
        .battlefield(P1, &[BLOODSTAINED_MIRE])
        .hand(P1, &[WASTELAND, GUIDE_OF_SOULS, CABAL_THERAPY])
        .library(
            P1,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, SCRUBLAND],
        );
    let mut live = Live::new(&CARDS, &scenario).unwrap();
    for action in [
        ME.plays(POLLUTED_DELTA),
        ME.activates(POLLUTED_DELTA, 0),
        Resolve,
        ME.picks_up_to(UNDERGROUND_SEA),
    ] {
        live.act(action).unwrap();
    }
    let mut s = *live.state();
    // Every sampled world tests the land and its activation.
    let held = s.zone(ZoneKey::Of(P1, Zone::Hand));
    for slot in Slot::all().filter(|&slot| held.contains(slot)) {
        s.reveal(&mut Sink::off(), P1, slot);
    }
    (live.table().clone(), s)
}

#[test]
fn rejects_the_pile_without_replacement_mana() {
    let (t, mut s) = before_wasteland(false);
    let mut x = Scratch::new();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("expected priority after fetching");
    };
    let mut agent = challenger(&t, 22);
    agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
    let stats = agent.prover_stats();
    assert_eq!(stats.proofs, 1);
    assert!(stats.worlds >= 8);
    assert_eq!(stats.adopted, 0);
}

/// Wasteland takes the first Sea. The second Sea and a Petal must pay
/// for the Oracle before Therapy can take it on turn five.
#[test]
fn wins_after_wasteland_before_discard() {
    use vellum_engine::{Choice, DecisionKind, Outcome};
    let (t, mut s) = before_wasteland(true);
    let mut agent = challenger(&t, 22);
    let mut x = Scratch::new();
    let mut at = AgentDecision(0);
    // Play and activate Wasteland targeting the Sea, then fetch Scrubland
    // and cast the Guide. Let each ability resolve before the next play.
    let mut actions = [
        WASTELAND,
        WASTELAND,
        UNDERGROUND_SEA,
        BLOODSTAINED_MIRE,
        SCRUBLAND,
        GUIDE_OF_SOULS,
    ]
    .into_iter()
    .peekable();
    loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Over(outcome) => {
                assert_eq!(outcome, Outcome::Win(P0));
                assert_eq!(actions.next(), None);
                assert_eq!(agent.prover_stats().completed, 1);
                return;
            }
            Step::Decide(d) => d,
        };
        assert!(s.turn().number() <= 4);
        let obs = observe(&s, &t, &mut x, d.decider);
        let c = if d.decider == P0 {
            let c = agent.choose(obs, &d, at);
            if at == AgentDecision(0) {
                assert!(agent.follows_plan(), "{:?}", agent.prover_stats());
            }
            at = at.next();
            c
        } else if s.turn().number() == 3
            && s.turn().step() == TurnStep::PrecombatMain
            && (d.kind != DecisionKind::Priority || s.stack().is_empty())
            && let Some(c) = (0..d.len()).map(Choice::at).find(|&c| {
                d.candidates
                    .object(c)
                    .or_else(|| d.candidates.option(c)?.object_named(&s))
                    .is_some_and(|slot| Some(&s.definition_name(&t, slot)) == actions.peek())
            })
        {
            actions.next();
            c
        } else {
            vellum_search::PassAgent.choose(obs, &d, at)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
}

/// Seed 14 on turn 6: after fetching Underground Sea and resolving two Dark Rituals into
/// Doomsday, P0 still has a legal Marsh Flats play before passing to its winning turn. The
/// checked plan must play Marsh Flats before passing, avoid activating it into the prepared
/// library, and still complete the library win on turn 8.
#[test]
fn the_checked_plan_plays_a_safe_land_before_passing() {
    const LANDS: [&str; 2] = [ISLAND, POLLUTED_DELTA];
    const HAND: [&str; 8] = [
        PONDER,
        PONDER,
        THOUGHTSEIZE,
        DOOMSDAY,
        DOOMSDAY,
        DARK_RITUAL,
        DARK_RITUAL,
        MARSH_FLATS,
    ];
    let mut owned = LANDS.to_vec();
    owned.extend(HAND);
    let scenario = Scenario::new("Seed 14 turn 6 Doomsday with Marsh Flats in hand")
        .at(6, P0, TurnStep::PrecombatMain)
        .life(P0, 20)
        .battlefield(P0, &LANDS)
        .hand(P0, &HAND)
        .library(P0, rest_of(LEGACY_DOOMSDAY, &owned).leak())
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20]);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let mut x = Scratch::new();
    let mut settings = goldfish_settings();
    settings.work = 3_000_000;
    let mut agent = LongSearch::<Small>::new(&t, settings, 14);
    let mut at = AgentDecision(0);
    let mut played_marsh_flats_turn_6 = false;
    let mut cast_doomsday = false;
    let mut activated_marsh_flats_after_doomsday = false;
    loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Over(outcome) => {
                assert_eq!(outcome, vellum_engine::Outcome::Win(P0));
                assert_eq!(s.turn().number(), 8);
                assert_eq!(agent.prover_stats().completed, 1);
                assert!(
                    played_marsh_flats_turn_6,
                    "skipped legal Marsh Flats land drop before passing turn 6"
                );
                assert!(
                    !activated_marsh_flats_after_doomsday,
                    "activated Marsh Flats into the prepared Doomsday library"
                );
                return;
            }
            Step::Decide(d) => d,
        };
        assert!(s.turn().number() <= 8);
        let obs = observe(&s, &t, &mut x, d.decider);
        let c = if d.decider == P0 {
            let c = agent.choose(obs, &d, at);
            if let Some(opt) = d.candidates.option(c) {
                match opt {
                    Opt::PlayLand(slot)
                        if s.turn().number() == 6
                            && t.def(s.definition(slot).record(&t).0).name == MARSH_FLATS =>
                    {
                        played_marsh_flats_turn_6 = true;
                    }
                    Opt::Cast { slot, .. }
                        if t.def(s.definition(slot).record(&t).0).name == DOOMSDAY =>
                    {
                        cast_doomsday = true;
                    }
                    Opt::Activate { slot, .. }
                        if cast_doomsday
                            && t.def(s.definition(slot).record(&t).0).name == MARSH_FLATS =>
                    {
                        activated_marsh_flats_after_doomsday = true;
                    }
                    _ => {}
                }
            }
            at = at.next();
            c
        } else {
            vellum_search::PassAgent.choose(obs, &d, at)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
}

/// Even when the only land drop in hand is a fetch land and there is no fetch land already on
/// the battlefield, the checked plan plays it before passing without activating it into the
/// prepared library.
#[test]
fn the_checked_plan_plays_a_fetch_land_without_shuffling_the_pile() {
    let scenario = Scenario::new("Doomsday passing with Marsh Flats in hand")
        .at(6, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP])
        .hand(P0, &[DOOMSDAY, MARSH_FLATS, PONDER])
        .library(
            P0,
            &[
                STREET_WRAITH,
                STREET_WRAITH,
                STREET_WRAITH,
                THASSAS_ORACLE,
                SWAMP,
                SWAMP,
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20]);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let mut x = Scratch::new();
    let mut agent = LongSearch::<Small>::new(&t, goldfish_settings(), 14);
    let mut at = AgentDecision(0);
    let mut played_marsh_flats_turn_6 = false;
    let mut cast_doomsday = false;
    let mut activated_marsh_flats_after_doomsday = false;
    loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Over(outcome) => {
                assert_eq!(outcome, vellum_engine::Outcome::Win(P0));
                assert_eq!(s.turn().number(), 8);
                assert_eq!(agent.prover_stats().completed, 1);
                assert!(
                    played_marsh_flats_turn_6,
                    "skipped legal Marsh Flats land drop before passing turn 6"
                );
                assert!(
                    !activated_marsh_flats_after_doomsday,
                    "activated Marsh Flats into the prepared Doomsday library"
                );
                return;
            }
            Step::Decide(d) => d,
        };
        assert!(s.turn().number() <= 8);
        let obs = observe(&s, &t, &mut x, d.decider);
        let c = if d.decider == P0 {
            let c = agent.choose(obs, &d, at);
            if let Some(opt) = d.candidates.option(c) {
                match opt {
                    Opt::PlayLand(slot)
                        if s.turn().number() == 6
                            && t.def(s.definition(slot).record(&t).0).name == MARSH_FLATS =>
                    {
                        played_marsh_flats_turn_6 = true;
                    }
                    Opt::Cast { slot, .. }
                        if t.def(s.definition(slot).record(&t).0).name == DOOMSDAY =>
                    {
                        cast_doomsday = true;
                    }
                    Opt::Activate { slot, .. }
                        if cast_doomsday
                            && t.def(s.definition(slot).record(&t).0).name == MARSH_FLATS =>
                    {
                        activated_marsh_flats_after_doomsday = true;
                    }
                    _ => {}
                }
            }
            at = at.next();
            c
        } else {
            vellum_search::PassAgent.choose(obs, &d, at)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
}

/// An immediate win on the current turn is taken right away without passing, even when a land
/// is available in hand; and a land whose entry trigger would disrupt a prepared library
/// (Undercity Sewers' surveil) is not spliced into a passing plan.
#[test]
fn the_checked_plan_preserves_immediate_wins_and_skips_disruptive_lands() {
    // Immediate win this turn with a land in hand: wins on turn 4 without passing.
    let immediate = Scenario::new("Immediate Oracle win with Marsh Flats in hand")
        .at(4, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[UNDERGROUND_SEA, UNDERGROUND_SEA])
        .hand(P0, &[THASSAS_ORACLE, MARSH_FLATS])
        .library(P0, &[ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20]);
    let (t, mut s) = vellum_scenario::position(&CARDS, &immediate).unwrap();
    let mut x = Scratch::new();
    let mut settings = goldfish_settings();
    settings.work = 3_000_000;
    let mut agent = LongSearch::<Small>::new(&t, settings, 14);
    let mut at = AgentDecision(0);
    loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Over(outcome) => {
                assert_eq!(outcome, vellum_engine::Outcome::Win(P0));
                assert_eq!(s.turn().number(), 4);
                break;
            }
            Step::Decide(d) => d,
        };
        assert_eq!(s.turn().number(), 4);
        let obs = observe(&s, &t, &mut x, d.decider);
        let c = if d.decider == P0 {
            let c = agent.choose(obs, &d, at);
            at = at.next();
            c
        } else {
            vellum_search::PassAgent.choose(obs, &d, at)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }

    // Two-turn Doomsday plan where the only land in hand is Undercity Sewers (surveil 1 on
    // entry): must not break the checked plan by splicing an entry trigger after Doomsday.
    let sewers = Scenario::new("Doomsday passing with Undercity Sewers in hand")
        .at(4, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP])
        .hand(P0, &[DOOMSDAY, UNDERCITY_SEWERS])
        .library(
            P0,
            &[
                STREET_WRAITH,
                STREET_WRAITH,
                STREET_WRAITH,
                THASSAS_ORACLE,
                SWAMP,
                SWAMP,
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20]);
    let (t, mut s) = vellum_scenario::position(&CARDS, &sewers).unwrap();
    let mut x = Scratch::new();
    let mut agent = LongSearch::<Small>::new(&t, settings, 14);
    let mut at = AgentDecision(0);
    loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Over(outcome) => {
                assert_eq!(outcome, vellum_engine::Outcome::Win(P0));
                assert_eq!(s.turn().number(), 6);
                assert_eq!(agent.prover_stats().completed, 1);
                break;
            }
            Step::Decide(d) => d,
        };
        assert!(s.turn().number() <= 6);
        let obs = observe(&s, &t, &mut x, d.decider);
        let c = if d.decider == P0 {
            let c = agent.choose(obs, &d, at);
            at = at.next();
            c
        } else {
            vellum_search::PassAgent.choose(obs, &d, at)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
}
