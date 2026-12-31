//! Taking back a cast before its costs are paid: the game returns to the human's priority as
//! it was, and the replay never records the cast.

use vellum_cards::CARDS;
use vellum_cards::decks::test_deck;
use vellum_engine::Seat;
use vellum_engine::card::Purpose;
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Kind, StackItem};
use vellum_session::replay::Entry;
use vellum_session::{
    CandidateIndex, Game, PlayerView, SessionError, SessionId, StartGame, Status, StopsSetting,
};

fn owned(deck: &[(u8, &str)]) -> Vec<(u8, String)> {
    deck.iter().map(|&(n, name)| (n, name.to_owned())).collect()
}

const SESSION: SessionId = SessionId(1);

fn new_game() -> Game {
    let start = StartGame {
        format: vellum_session::Format::CONSTRUCTED,
        seed: 1,
        decks: vec![owned(test_deck(2).list), owned(test_deck(2).list)],
        humans: vec![Seat::P0],
        agents: StartGame::others(2, &[Seat::P0], "random"),
        stops: StopsSetting::SMART,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    };
    Game::new(&CARDS, &start, SESSION).unwrap()
}

/// Plays on to the human's next decision or the end, and returns the view there.
fn to_human(game: &mut Game) -> PlayerView {
    let mut last = None;
    while let Some(view) = game.next_view() {
        last = Some(view);
    }
    last.expect("the game plays on from where it is")
}

fn deciding(view: &PlayerView) -> Option<&vellum_session::protocol::DecisionView> {
    match &view.status {
        Status::Deciding { decision } => Some(decision),
        _ => None,
    }
}

/// Answers `index` and plays on to the human's next decision.
fn answer(game: &mut Game, view: &PlayerView, index: usize) -> PlayerView {
    let id = deciding(view).unwrap().id;
    game.choose(game.answer(id, CandidateIndex(index as u16)).unwrap());
    to_human(game)
}

/// Plays the game with the human passing or playing a land, until they hold priority with a
/// spell whose cast asks for a target: the view there, and that cast's index. On the way, a
/// trigger's target asked once a cast is complete (an enters trigger, as smart stops let the
/// spell resolve) is checked to be no part of the cast: it cannot be taken back.
fn to_a_targeted_cast(game: &mut Game) -> (PlayerView, usize) {
    let mut view = to_human(game);
    for _ in 0..400 {
        let d = deciding(&view).expect("the game goes on");
        if d.kind == Kind::Priority && !d.halt {
            for (i, c) in d.candidates.iter().enumerate() {
                if !matches!(c.option, Candidate::Cast { .. }) {
                    continue;
                }
                // Look ahead in a copy of the game: does the cast ask a target?
                let mut ahead = Game::from_replay(&CARDS, game.replay(), SESSION).unwrap().0;
                let next = answer(&mut ahead, &view, i);
                let Some(n) = deciding(&next).filter(|n| n.kind == Kind::Target) else {
                    continue;
                };
                let Candidate::Cast { slot, .. } = c.option else {
                    unreachable!("a cast");
                };
                match next.stack.last() {
                    Some(StackItem::Spell { slot: s, .. }) if *s == slot => return (view, i),
                    Some(StackItem::Ability {
                        triggered: true, ..
                    }) => {
                        assert!(!n.cancellable, "a trigger's target is no part of a cast");
                    }
                    _ => {}
                }
            }
        }
        let land = d
            .candidates
            .iter()
            .position(|c| matches!(c.option, Candidate::PlayLand { .. }));
        // Pass, or play a land; the first candidate of any other decision.
        let pass = d
            .candidates
            .iter()
            .position(|c| matches!(c.option, Candidate::Pass));
        view = answer(game, &view, land.or(pass).unwrap_or(0));
    }
    panic!("no targeted cast in 400 decisions");
}

#[test]
fn a_cast_taken_back_at_its_target_returns_to_priority_as_it_was() {
    let mut game = new_game();
    let (before, cast) = to_a_targeted_cast(&mut game);
    assert!(
        !deciding(&before).unwrap().cancellable,
        "priority itself is not"
    );
    let state = *game.state();
    let log = game.replay().log.clone();

    let targeting = answer(&mut game, &before, cast);
    let asked = deciding(&targeting).unwrap();
    assert_eq!(asked.kind, Kind::Target);
    assert!(asked.cancellable, "an unpaid cast can be taken back");
    assert!(game.open().unwrap().cancel(asked.id).is_ok());

    let again = game.cancel().unwrap();
    let d = deciding(&again).unwrap();
    assert_eq!(d.kind, Kind::Priority);
    assert!(!d.cancellable);
    assert_ne!(d.id, deciding(&before).unwrap().id, "a new decision");
    assert!(again.events.is_empty(), "nothing happened");
    assert_eq!(*game.state(), state, "the game is as it was");
    assert_eq!(game.replay().log, log, "the replay forgets the cast");
    assert_eq!(again.objects, before.objects);
    assert_eq!(again.stack, before.stack);
    assert_eq!(game.cancel(), Err(SessionError::NotCancellable));
    // The old decision's answers are stale.
    assert!(game.answer(asked.id, CandidateIndex(0)).is_err());

    // Cast again, and switch to full control while choosing its target: taking the cast back
    // keeps the new stops, recorded at the priority.
    let targeting = answer(&mut game, &again, cast);
    assert!(deciding(&targeting).unwrap().cancellable);
    game.set_stops(StopsSetting::EXACT).unwrap();
    let again = game.cancel().unwrap();
    assert_eq!(again.stops, StopsSetting::EXACT);
    assert_eq!(game.replay().log[..log.len()], log[..]);
    assert_eq!(
        game.replay().log[log.len()..],
        [Entry::Stops {
            seat: 0,
            stops: StopsSetting::EXACT
        }]
    );

    // Cast again and see it through: once its costs are paid, it stays cast.
    let mut view = answer(&mut game, &again, cast);
    while let Some(d) = deciding(&view)
        && d.cancellable
    {
        view = answer(&mut game, &view, 0);
    }
    assert!(!view.stack.is_empty(), "the spell was cast");
    assert_eq!(game.cancel(), Err(SessionError::NotCancellable));
    // The replay reproduces the game without the cast taken back, but for the count of
    // decisions in the ids, which counted the one taken back.
    let (_, mut replayed) = Game::from_replay(&CARDS, game.replay(), SESSION).unwrap();
    if let (Status::Deciding { decision: r }, Status::Deciding { decision: v }) =
        (&mut replayed.status, &view.status)
    {
        assert!(r.id.seq < v.id.seq);
        r.id = v.id;
    }
    assert_eq!(replayed, view);
}

/// A cast taken back has no event: the script beside its view puts the card in the hand
/// again, by what the two tables differ in.
#[test]
fn a_cast_taken_back_flies_its_card_to_the_hand_again() {
    let mut game = new_game();
    let (before, cast) = to_a_targeted_cast(&mut game);
    let Candidate::Cast { slot, .. } = deciding(&before).unwrap().candidates[cast].option else {
        unreachable!("a cast");
    };
    let card = before.objects.iter().find(|o| o.slot == slot).unwrap();
    let name = card.name.as_deref().expect("the human's own card");
    let casting = answer(&mut game, &before, cast);
    let text = |view: &PlayerView| view.script.as_ref().expect("a script").to_string();
    assert_eq!(
        text(&casting),
        format!("fly #{slot} ({name}) hand>stack cast <- you\n")
    );
    let back = game.cancel().unwrap();
    assert_eq!(
        text(&back),
        format!("fly #{slot} ({name}) stack>hand return\n")
    );
}

use vellum_cards::names;
use vellum_scenario::{P0, P1, Permanent, Scenario};

const EXILE_PAYMENT_SETUP: Scenario = Scenario::new("mana before an exile selection")
    .permanents(P0, &[Permanent::new(names::ISLAND); 3])
    .hand(P0, &[names::ABHORRENT_OCULUS])
    .graveyard(
        P0,
        &[
            names::PLAINS,
            names::ISLAND,
            names::OUST,
            names::REPRIEVE,
            names::COUNTERSPELL,
            names::STOCK_UP,
            names::THIRST_FOR_DISCOVERY,
        ],
    )
    .library(P0, &[names::ISLAND; 10])
    .library(P1, &[names::ISLAND; 10]);

/// Paying mana before the additional-cost picker is still part of the cancellable cast.
#[test]
fn exile_cost_picker_follows_mana_and_cancel_restores_payment() {
    use vellum_search::Budget;
    use vellum_session::Prepared;
    use vellum_session::protocol::{GameEvent, ZoneName};

    let stops = StopsSetting::EXACT;
    let (table, state) = vellum_scenario::position(&CARDS, &EXILE_PAYMENT_SETUP).unwrap();
    let random = vellum_search::agent("random").unwrap();
    let mut game = Game::prepared(
        Prepared {
            rolls: Vec::new(),
            agents: Prepared::across(Seat::P0, (random.new)(&table, 1, Budget::DEFAULT)),
            stand_in: (random.new)(&table, 2, Budget::DEFAULT),
            scripted: false,
            hand_over: None,
            table,
            state,
            human: Seat::P0,
            stops,
        },
        SESSION,
    );
    let before = to_human(&mut game);
    let state = *game.state();
    let cast = deciding(&before)
        .unwrap()
        .candidates
        .iter()
        .position(|c| matches!(c.option, Candidate::Cast { .. }))
        .unwrap();
    {
        let mut choosing = answer(&mut game, &before, cast);
        while matches!(
            deciding(&choosing).unwrap().kind,
            Kind::ManaPayment | Kind::PaymentPlan
        ) {
            choosing = answer(&mut game, &choosing, 0);
        }
        assert!(deciding(&choosing).unwrap().prompt.is(Purpose::ExileCost));
        assert!(
            deciding(&choosing)
                .unwrap()
                .prompt
                .buttons
                .iter()
                .any(|b| b.id == ButtonId::Cancel)
        );
        assert_eq!(
            choosing
                .objects
                .iter()
                .filter(|o| o.zone == ZoneName::Battlefield && o.tapped)
                .count(),
            3,
            "mana sources tapped before selection"
        );
        assert_eq!(choosing.players.you().graveyard.len(), 7);
        assert!(deciding(&choosing).unwrap().cancellable);
        let restored = game.cancel().unwrap();
        assert_eq!(*game.state(), state);
        assert_eq!(restored.objects, before.objects);
        // A restored decision has a fresh id; use it for the next attempt.
        let mut again = answer(&mut game, &restored, cast);
        while matches!(
            deciding(&again).unwrap().kind,
            Kind::ManaPayment | Kind::PaymentPlan
        ) {
            again = answer(&mut game, &again, 0);
        }
        while deciding(&again).is_some_and(|d| d.prompt.is(Purpose::ExileCost)) {
            again = answer(&mut game, &again, 0);
            assert!(
                !again
                    .events
                    .iter()
                    .any(|e| matches!(e, GameEvent::Mana { .. } | GameEvent::Tap { .. })),
                "no selection pays or taps mana twice"
            );
        }
        assert_eq!(again.players.you().graveyard.len(), 1);
        assert_eq!(
            again
                .objects
                .iter()
                .filter(|o| o.zone == ZoneName::Exile)
                .count(),
            6
        );
        assert!(matches!(again.stack.last(), Some(StackItem::Spell { .. })));
        assert!(!deciding(&again).unwrap().cancellable);
    }
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one scenario, set up and then checked step by step"
)]
fn cancelling_an_activation_restores_the_cards_available_to_pay_it() {
    use vellum_card::definition::card;
    use vellum_card::effect::build::{gain_life, you};
    use vellum_card::{Ability, CardDef, Cost, CostPart, Face, Filter, Types, Zone};
    use vellum_engine::CardTable;
    use vellum_search::Budget;
    use vellum_session::Prepared;

    const OUTLET_NAME: &str = "Test Card Outlet";
    const LAND_NAME: &str = "Test Land";
    static OUTLET: CardDef = card(
        OUTLET_NAME,
        &[Face {
            types: Types::ARTIFACT,
            abilities: &[
                Ability::activated(Cost::part(&CostPart::discard(Filter::Any)))
                    .effect(&gain_life(you(), 1)),
                Ability::activated(Cost::part(&CostPart::exile(
                    3,
                    Zone::Graveyard,
                    Filter::Any,
                )))
                .effect(&gain_life(you(), 2)),
            ],
            ..Face::EMPTY
        }],
    );
    static LAND: CardDef = card(
        LAND_NAME,
        &[Face {
            types: Types::LAND,
            ..Face::EMPTY
        }],
    );
    static CARDS: CardTable = CardTable::new(&[&OUTLET, &LAND]);

    const SETUP: Scenario = Scenario::new("choosing cards to pay for an ability")
        .battlefield(P0, &[OUTLET_NAME])
        .hand(P0, &[LAND_NAME, OUTLET_NAME])
        .graveyard(P0, &[LAND_NAME, OUTLET_NAME, LAND_NAME, OUTLET_NAME])
        .library(P0, &[LAND_NAME; 10])
        .library(P1, &[LAND_NAME; 10]);
    let (table, state) = vellum_scenario::position(&CARDS, &SETUP).unwrap();
    let random = vellum_search::agent("random").unwrap();
    let mut game = Game::prepared(
        Prepared {
            agents: Prepared::across(Seat::P0, (random.new)(&table, 1, Budget::DEFAULT)),
            stand_in: (random.new)(&table, 2, Budget::DEFAULT),
            scripted: false,
            rolls: Vec::new(),
            hand_over: None,
            table,
            state,
            human: Seat::P0,
            stops: StopsSetting::EXACT,
        },
        SESSION,
    );
    let mut before = to_human(&mut game);
    let state = *game.state();
    let log = game.replay().log.clone();
    for (ability, purpose) in [(0, Purpose::Discard), (1, Purpose::ExileCost)] {
        let activate = deciding(&before)
            .unwrap()
            .candidates
            .iter()
            .position(
                |c| matches!(c.option, Candidate::Activate { ability: n, .. } if n == ability),
            )
            .unwrap();
        let mut choosing = answer(&mut game, &before, activate);
        assert!(
            deciding(&choosing)
                .unwrap()
                .prompt
                .buttons
                .iter()
                .any(|b| b.id == ButtonId::Cancel)
        );
        if purpose == Purpose::ExileCost {
            assert!(deciding(&choosing).unwrap().prompt.is(purpose));
            // With four cards for three picks, choosing the oldest still leaves a choice.
            let oldest = choosing.players.you().graveyard[0];
            let pick = deciding(&choosing)
                .unwrap()
                .candidates
                .iter()
                .position(|c| c.option == Candidate::Object { slot: oldest })
                .unwrap();
            choosing = answer(&mut game, &choosing, pick);
        }
        let picker = deciding(&choosing).unwrap();
        assert!(
            picker.prompt.is(purpose),
            "expected {purpose:?}, got {picker:?}"
        );
        assert!(picker.cancellable);
        let restored = game.cancel().unwrap();
        assert_eq!(*game.state(), state);
        assert_eq!(game.replay().log, log);
        assert_eq!(restored.objects, before.objects);
        assert_eq!(restored.stack, before.stack);
        assert_eq!(deciding(&restored).unwrap().kind, Kind::Priority);
        before = restored;
    }
}

/// Monastery Raid's freerunning cost has an {X}, which is asked for once that way to cast it is
/// chosen.
#[test]
fn a_freerunning_cast_taken_back_at_its_x_pays_nothing() {
    use vellum_engine::TurnStep;
    use vellum_search::Budget;
    use vellum_session::Prepared;

    const SETUP: Scenario = Scenario::new("a freerunning cost with X after combat damage")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::HOOKBLADE_VETERAN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::MONASTERY_RAID])
        .library(P0, &[names::ISLAND; 4])
        .library(P1, &[names::ISLAND; 4]);
    let (table, state) = vellum_scenario::position(&CARDS, &SETUP).unwrap();
    let random = vellum_search::agent("random").unwrap();
    let mut game = Game::prepared(
        Prepared {
            rolls: Vec::new(),
            agents: Prepared::across(Seat::P0, (random.new)(&table, 1, Budget::DEFAULT)),
            stand_in: (random.new)(&table, 2, Budget::DEFAULT),
            scripted: false,
            hand_over: None,
            table,
            state,
            human: Seat::P0,
            stops: StopsSetting::EXACT,
        },
        SESSION,
    );
    let freerunning = |c: &vellum_session::protocol::CandidateView| matches!(&c.option, Candidate::Cast { costs, .. } if !costs.is_empty());
    // The Assassin attacks, and the player passes until the second main phase.
    let mut before = to_human(&mut game);
    let cast = loop {
        let decision = deciding(&before).expect("the turn goes on to its second main phase");
        if let Some(cast) = decision.candidates.iter().position(freerunning) {
            break cast;
        }
        let on = (decision.candidates.iter())
            .position(|c| matches!(c.option, Candidate::Attack { .. } | Candidate::Pass))
            .unwrap_or(0);
        before = answer(&mut game, &before, on);
    };
    let state = *game.state();
    let choosing = answer(&mut game, &before, cast);
    let x = deciding(&choosing).unwrap();
    assert_eq!(x.kind, Kind::X);
    assert!(x.prompt.buttons.iter().any(|b| b.id == ButtonId::Cancel));
    let restored = game.cancel().unwrap();
    assert_eq!(*game.state(), state);
    assert_eq!(restored.objects, before.objects);
    assert!(restored.stack.is_empty());
    assert!((deciding(&restored).unwrap().candidates.iter()).any(freerunning));
}

const ESCALATE_SETUP: vellum_scenario::Scenario =
    vellum_scenario::Scenario::new("escalate paid by discarding")
        .at(
            1,
            vellum_scenario::P0,
            vellum_engine::TurnStep::PrecombatMain,
        )
        .hand(
            vellum_scenario::P0,
            &[
                vellum_cards::names::COLLECTIVE_BRUTALITY,
                vellum_cards::names::ISLAND,
                vellum_cards::names::FOREST,
                vellum_cards::names::PLAINS,
            ],
        )
        .battlefield(
            vellum_scenario::P0,
            &[vellum_cards::names::SWAMP, vellum_cards::names::SWAMP],
        )
        .battlefield(vellum_scenario::P1, &[vellum_cards::names::GRIZZLY_BEARS])
        .library(vellum_scenario::P0, &[vellum_cards::names::ISLAND; 6])
        .library(vellum_scenario::P1, &[vellum_cards::names::ISLAND; 6]);

/// The cards for escalate are asked for after the mana, and taking the spell back there returns
/// the mana, the modes and the card already picked.
#[test]
fn a_spell_taken_back_as_it_discards_for_escalate_discards_nothing() {
    use vellum_search::Budget;
    use vellum_session::Prepared;

    let (table, state) = vellum_scenario::position(&CARDS, &ESCALATE_SETUP).unwrap();
    let random = vellum_search::agent("random").unwrap();
    let mut game = Game::prepared(
        Prepared {
            rolls: Vec::new(),
            agents: Prepared::across(Seat::P0, (random.new)(&table, 1, Budget::DEFAULT)),
            stand_in: (random.new)(&table, 2, Budget::DEFAULT),
            scripted: false,
            hand_over: None,
            table,
            state,
            human: Seat::P0,
            stops: StopsSetting::EXACT,
        },
        SESSION,
    );
    let before = to_human(&mut game);
    let state = *game.state();
    let mut view = answer(&mut game, &before, {
        (deciding(&before).unwrap().candidates.iter())
            .position(|c| matches!(c.option, Candidate::Cast { .. }))
            .unwrap()
    });
    // The last answer to the mode question is a mode, and the first is to stop once one is chosen.
    while !deciding(&view).unwrap().prompt.is(Purpose::Discard) {
        let modes = deciding(&view).unwrap().prompt.is(Purpose::Modes);
        let last = deciding(&view).unwrap().candidates.len() - 1;
        view = answer(&mut game, &view, if modes { last } else { 0 });
    }
    let picked = answer(&mut game, &view, 0);
    let asked = deciding(&picked).unwrap();
    assert!(asked.prompt.is(Purpose::Discard), "a second card is owed");
    assert!(asked.cancellable);
    let restored = game.cancel().unwrap();
    assert_eq!(*game.state(), state);
    assert_eq!(restored.objects, before.objects);
}

/// A replay can show the selected cards, but only the session can check that cancelling
/// after a payable selection forgets both the targets and the proposed payment.
#[test]
fn cancelling_delve_restores_the_unpaid_targeted_spell() {
    use crate::play::Play;
    use vellum_cards::names::{
        FOREST, GRIZZLY_BEARS, ISLAND, MOUNTAIN, PLAINS, SWAMP, WILL_OF_THE_NAGA,
    };
    use vellum_session::protocol::{Side, ZoneName};

    let board = Scenario::new("delve after choosing a target")
        .hand(P0, &[WILL_OF_THE_NAGA])
        .battlefield(P0, &[ISLAND; 2])
        .graveyard(P0, &[PLAINS, SWAMP, MOUNTAIN, FOREST, names::STOCK_UP])
        .battlefield(P1, &[GRIZZLY_BEARS, names::HILL_GIANT])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6]);
    let mut play = Play::scenario(&board);
    let before = *play.game.state();
    let log = play.game.replay().log.clone();
    let spell = play.named(WILL_OF_THE_NAGA, ZoneName::Hand, Side::YOU)[0];
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::OPPONENT)[0];
    play.on(spell);
    play.on(bears);
    play.press(ButtonId::Confirm);
    assert!(play.decision().prompt.is(Purpose::Delve));
    let cards = play.view.players.you().graveyard.clone();
    for &slot in &cards[..3] {
        play.on(slot);
    }
    assert!(play.prompt().contains("confirm(Submit 3)"));
    assert!(play.on(cards[3]).unwrap().contains("confirm[Submit 4]"));
    assert!(play.decision().cancellable);
    play.view = play.game.cancel().unwrap();
    assert_eq!(play.decision().kind, Kind::Priority);
    assert_eq!(*play.game.state(), before);
    assert_eq!(play.game.replay().log, log);
    assert_eq!(play.view.players.you().graveyard, cards);
}

/// A scenario can choose a payment, but only the session can cancel a pending
/// activation and restore its replay as well as the permanents that could pay.
#[test]
fn cancelling_crew_before_or_after_the_cost_choice_restores_priority() {
    use crate::common::english;
    use crate::play::Play;
    use vellum_session::protocol::{Side, ZoneName};

    let mut play = Play::scenario(
        &Scenario::new("crew with creatures or loyalty").battlefield(
            P0,
            &[
                names::HEART_OF_KIRAN,
                names::GEIST_OF_THE_MOORS,
                names::JACE_THE_MIND_SCULPTOR,
                names::NICOL_BOLAS_PLANESWALKER,
            ],
        ),
    );
    let before = *play.game.state();
    let log = play.game.replay().log.clone();
    for choose_loyalty in [false, true] {
        let vehicle = play.named(names::HEART_OF_KIRAN, ZoneName::Battlefield, Side::YOU)[0];
        play.on(vehicle);
        let decision = play.decision();
        assert!(decision.prompt.is(Purpose::CostChoice));
        assert_eq!(decision.candidates.len(), 2);
        assert!(english(&decision.candidates[0].label).contains("power 3"));
        assert!(english(&decision.candidates[1].label).contains("loyalty counter"));
        if choose_loyalty {
            play.press(ButtonId::Option { index: 1 });
            assert!(play.decision().prompt.is(Purpose::RemoveCountersAmong));
            assert_eq!(play.decision().candidates.len(), 2);
        }
        assert!(play.decision().cancellable);
        play.view = play.game.cancel().unwrap();
        assert_eq!(play.decision().kind, Kind::Priority);
        assert_eq!(*play.game.state(), before);
        assert_eq!(play.game.replay().log, log);
    }
}

#[test]
fn cancelling_a_graveyard_activation_restores_the_selected_copy_in_order() {
    use crate::play::Play;
    use vellum_cards::names::{PLAINS, SOUL_OF_THEROS as SOUL};
    use vellum_session::protocol::{Side, ZoneName};

    let board = Scenario::new("two copies separated by another card")
        .battlefield(
            P0,
            &[
                names::GRIZZLY_BEARS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .graveyard(P0, &[SOUL, names::ISLAND, SOUL])
        .graveyard(P1, &[SOUL])
        .hand(P0, &[PLAINS])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6]);
    let mut play = Play::with(
        &board,
        None,
        StopsSetting {
            auto_tap: false,
            ..StopsSetting::SMART
        },
    );
    let before = *play.game.state();
    let copies = play.named(SOUL, ZoneName::Graveyard, Side::YOU);
    assert_eq!(copies.len(), 2);
    for &source in &copies {
        play.on(source);
        assert!(play.decision().prompt.is(Purpose::Mana));
        assert!(matches!(
            play.view.stack.last(),
            Some(StackItem::Ability { source: Some(slot), .. }) if *slot == source
        ));
        play.view = play.game.cancel().unwrap();
        assert_eq!(*play.game.state(), before);
        assert!(play.view.stack.is_empty());
    }
    play.on(copies[1]);
    play.press(ButtonId::Auto);
    assert_eq!(play.object(copies[1]).zone, ZoneName::Exile);
    assert_eq!(play.object(copies[0]).zone, ZoneName::Graveyard);
    assert_eq!(
        play.named(SOUL, ZoneName::Graveyard, Side::OPPONENT).len(),
        1
    );
}
