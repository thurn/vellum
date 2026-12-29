//! Beholding objects as a spell is cast and choosing a side as a Siege enters, as both players see them.

use crate::common::{english, views};
use crate::play::{Casts, Play, card};
use vellum_cards::names::{
    CAUSTIC_EXHALE, CELESTIAL_REUNION, CHAMPIONS_OF_THE_PERFECT, DRAGON_HATCHLING, ELVISH_WARRIOR,
    FOREST, GRIZZLY_BEARS, HOLLOWMURK_SIEGE, ISLAND, LIGHTNING_BOLT, LLANOWAR_ELVES, MOUNTAIN,
    OSSEOUS_EXHALE, PLAINS, SHIVAN_DRAGON, SWAMP, WILD_UNRAVELING,
};
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{Choice, Decision, DecisionKind, Layout, Observation, Opt, TurnStep};
use vellum_protocol::prompt::{ButtonId, Purpose, ShapeBody};
use vellum_protocol::protocol::{PaidCost, Side, StackItem, Status, ZoneName};
use vellum_protocol::script::{Act, Mark};
use vellum_scenario::prelude::{P0, P1, Resolve, Scenario};
use vellum_scenario::{Action, Pick};
use vellum_search::{Agent, AgentDecision};

/// The attack of player 1's Grizzly Bears, after which player 0 has priority.
const ATTACK: &[Action] = &[
    Action::pass(P1),
    Action::choose(P1, DecisionKind::Attacker, GRIZZLY_BEARS),
    Action::pass(P1),
];

/// An opponent that attacks with every creature it can and does nothing else.
struct Attacks;

impl<L: Layout> Agent<L> for Attacks {
    fn choose(&mut self, _: Observation<'_, L>, d: &Decision<L>, _: AgentDecision) -> Choice {
        let attacker = (d.candidates.options()).position(|o| matches!(o, Opt::Attack { .. }));
        Choice(attacker.unwrap_or(0) as u16)
    }
}

/// `board` played to player 0's priority with the Grizzly Bears attacking them.
fn play_attacked(board: &Scenario) -> Play {
    let mut play = Play::against(board, Some(Box::new(Attacks)));
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::OPPONENT)[0];
    // Player 0 is asked first as combat begins, before the attack.
    if play.object(bears).combat.is_none() {
        play.press(ButtonId::Decline);
    }
    assert!(play.object(bears).combat.is_some(), "the Bears attack");
    play
}

/// Grizzly Bears attack player 0, who has priority and Osseous Exhale beside `hand`, with `table`.
const fn attacked(hand: &'static [&'static str], table: &'static [&'static str]) -> Scenario {
    Scenario::new("behold")
        .at(3, P1, TurnStep::BeginningOfCombat)
        .battlefield(P1, &[GRIZZLY_BEARS, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, hand)
        .battlefield(P0, table)
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(ATTACK)
}

/// The open prompt's title and the words of its buttons.
fn asked(play: &Play) -> (String, Vec<String>) {
    let prompt = &play.decision().prompt;
    let buttons = prompt.buttons.iter().map(|b| english(&b.label)).collect();
    (english(&prompt.title), buttons)
}

fn click_exhale(play: &mut Play) {
    let card = play.named(OSSEOUS_EXHALE, ZoneName::Hand, Side::YOU)[0];
    play.on(card);
}

fn press(play: &mut Play, label: &str) {
    let button = (play.decision().prompt.buttons.iter())
        .find(|b| english(&b.label) == label)
        .unwrap_or_else(|| panic!("no button {label:?} in {:?}", asked(play)))
        .id;
    play.press(button);
}

/// Arena asks it as a line over the table, not in the chooser of ways to cast
/// (`SsXhLYvN2gk` 21:09.5).
#[test]
fn a_spell_that_may_behold_asks_whether_to() {
    let mut play = play_attacked(&attacked(
        &[OSSEOUS_EXHALE],
        &[PLAINS, PLAINS, DRAGON_HATCHLING],
    ));
    click_exhale(&mut play);
    assert_eq!(
        asked(&play),
        (
            "Behold a Dragon?".to_owned(),
            vec!["Behold".to_owned(), "Decline".to_owned()]
        )
    );
    assert!(matches!(
        play.decision().prompt.body,
        ShapeBody::YesNo { .. }
    ));
}

#[test]
fn a_player_with_nothing_to_behold_is_not_asked() {
    let mut play = play_attacked(&attacked(&[OSSEOUS_EXHALE], &[PLAINS, PLAINS]));
    click_exhale(&mut play);
    let card = play.named(OSSEOUS_EXHALE, ZoneName::Stack, Side::YOU);
    assert_eq!(card.len(), 1, "a click casts it: {:?}", asked(&play));
}

/// Whether the player who chose to behold is asked which Dragon.
fn asks_which(hand: &'static [&'static str], table: &'static [&'static str]) -> Play {
    let mut play = play_attacked(&attacked(hand, table));
    click_exhale(&mut play);
    press(&mut play, "Behold");
    if play.decision().prompt.is(Purpose::Target) {
        let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::OPPONENT)[0];
        play.on(bears);
        if play.decision().prompt.is(Purpose::Target) {
            play.press(ButtonId::Confirm);
        }
    }
    play
}

/// Beholding the card in hand reveals it, so the player picks it even when it is the only one.
#[test]
fn a_lone_dragon_is_picked_in_the_hand_and_taken_on_the_table() {
    let play = asks_which(&[OSSEOUS_EXHALE, SHIVAN_DRAGON], &[PLAINS, PLAINS]);
    assert!(play.decision().prompt.is(Purpose::Behold));
    let play = asks_which(&[OSSEOUS_EXHALE], &[PLAINS, PLAINS, DRAGON_HATCHLING]);
    assert!(!play.decision().prompt.is(Purpose::Behold));
}

/// Both Dragons are picked where they lie, with none laid out in a tray
/// (`g_Oit-lEcs4` 12:08.5, 20:49.5).
#[test]
fn a_dragon_is_picked_in_the_hand_or_on_the_table() {
    let play = asks_which(
        &[OSSEOUS_EXHALE, SHIVAN_DRAGON],
        &[PLAINS, PLAINS, DRAGON_HATCHLING],
    );
    let prompt = &play.decision().prompt;
    assert_eq!(english(&prompt.title), "Behold a Dragon.");
    let ShapeBody::Pick { tray, .. } = &prompt.body else {
        panic!("expected a pick, not {:?}", prompt.body);
    };
    assert!(tray.is_empty(), "{tray:?}");
    assert_eq!(prompt.marks.len(), 2);
}

#[test]
fn both_players_see_that_a_dragon_was_beheld() {
    const CAST: &[Action] = &[
        Action::pass(P1),
        Action::choose(P1, DecisionKind::Attacker, GRIZZLY_BEARS),
        Action::pass(P1),
        Action::Cast {
            player: P0,
            card: OSSEOUS_EXHALE,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        Resolve,
    ];
    let board = attacked(&[OSSEOUS_EXHALE], &[PLAINS, PLAINS, DRAGON_HATCHLING]).actions(CAST);
    let views = views(&board, |_, _, _| {});
    let beheld = PaidCost::Beheld {
        what: "Dragon".to_owned(),
    };
    for seat in [0, 1] {
        assert!(views.iter().any(|frame| matches!(
            frame[seat].stack.first(),
            Some(StackItem::Spell { paid, .. }) if paid == std::slice::from_ref(&beheld)
        )));
        // Nothing happens to the Dragon on the table, so it is lit once to show which it was.
        let lit = (views.iter())
            .filter_map(|frame| frame[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .filter(|step| matches!(step.act, Act::Affect { .. }))
            .count();
        assert_eq!(lit, 1, "seat {seat}");
    }
}

/// Arena's words for a spell's choice of additional costs (`g_Oit-lEcs4` 12:05.5).
#[test]
fn a_spell_asks_which_additional_cost_to_pay_with_a_button_for_each() {
    let board = Scenario::new("additional cost")
        .at(3, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[GRIZZLY_BEARS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[WILD_UNRAVELING])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::against(&board, Some(Box::new(Casts)));
    let card = play.named(WILD_UNRAVELING, ZoneName::Hand, Side::YOU)[0];
    play.on(card);
    if play.decision().prompt.is(Purpose::Target) {
        play.press(ButtonId::Confirm);
    }
    let (title, buttons) = asked(&play);
    assert_eq!(title, "Choose an additional cost.");
    assert_eq!(buttons[..2], ["Blight 2.", "Pay {1}."]);
}

#[test]
fn a_spell_that_must_behold_or_pay_asks_which() {
    let board = Scenario::new("behold or pay")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[DRAGON_HATCHLING, SWAMP, SWAMP])
        .hand(P0, &[CAUSTIC_EXHALE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::scenario(&board);
    let card = play.named(CAUSTIC_EXHALE, ZoneName::Hand, Side::YOU)[0];
    play.on(card);
    if play.decision().prompt.is(Purpose::Target) {
        let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::OPPONENT)[0];
        play.on(bears);
    }
    let (title, buttons) = asked(&play);
    assert_eq!(title, "Choose an additional cost.");
    assert_eq!(buttons[..2], ["Behold a Dragon.", "Pay {1}."]);
}

const SIEGE: Scenario = Scenario::new("siege")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[SWAMP, FOREST])
    .hand(P0, &[HOLLOWMURK_SIEGE, ISLAND])
    .library(P0, &[ISLAND; 6])
    .library(P1, &[ISLAND; 6]);

/// Space presses the primary button. It must never choose the first word for the player.
#[test]
fn a_siege_requires_an_explicit_choice_of_word() {
    for (index, word) in [(0, "Sultai"), (1, "Abzan")] {
        let mut play = Play::scenario(&SIEGE);
        let card = play.named(HOLLOWMURK_SIEGE, ZoneName::Hand, Side::YOU)[0];
        play.on(card);
        let prompt = &play.decision().prompt;
        assert!(prompt.is(Purpose::Anchor), "{}", play.prompt());
        assert_eq!(prompt.buttons.len(), 2);
        assert!(prompt.buttons.iter().all(|b| b.enabled && !b.primary));
        play.press(ButtonId::Option { index });
        let siege = play.named(HOLLOWMURK_SIEGE, ZoneName::Battlefield, Side::YOU)[0];
        assert_eq!(play.object(siege).chosen.as_deref(), Some(word));
    }
}

/// The face of a Siege dims the paragraph of the word that was not chosen, so each player's view
/// says which paragraph the chosen word gives it.
#[test]
fn both_players_see_the_side_a_siege_took() {
    const ENTERS: &[Action] = &[
        Action::cast(P0, HOLLOWMURK_SIEGE),
        Resolve,
        Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 1 }),
    ];
    let board = SIEGE.actions(ENTERS);
    let views = views(&board, |_, _, _| {});
    for view in views.last().expect("a view") {
        let siege = (view.objects.iter())
            .find(|o| o.zone == ZoneName::Battlefield && o.chosen.is_some())
            .expect("the Siege chose a word");
        assert_eq!(siege.chosen.as_deref(), Some("Abzan"));
        let given = siege.anchored.as_deref().expect("its paragraph");
        assert!(given.starts_with("Abzan — Whenever you attack"), "{given}");
        assert!(!given.contains("Sultai"));
    }
}

/// The word belongs to the permanent, even when it entered above another spell and
/// the other player steals it after that spell resolves.
#[test]
fn both_players_keep_seeing_the_word_on_a_stolen_siege() {
    use vellum_cards::names::{LEYLINE_OF_ANTICIPATION, STEAL_ENCHANTMENT};
    use vellum_scenario::prelude::{ME, THEM, stack};

    const BOARD: Scenario = SIEGE
        .at(3, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP, FOREST, LEYLINE_OF_ANTICIPATION])
        .battlefield(P1, &[FOREST, FOREST, ISLAND, ISLAND])
        .hand(P1, &[GRIZZLY_BEARS, STEAL_ENCHANTMENT])
        .actions(&[
            THEM.casts(GRIZZLY_BEARS),
            ME.casts(HOLLOWMURK_SIEGE),
            Resolve,
            ME.chooses_anchor("Sultai"),
            stack(1),
            Resolve,
            THEM.casts(STEAL_ENCHANTMENT),
            THEM.targets(HOLLOWMURK_SIEGE),
            Resolve,
        ]);
    let views = views(&BOARD, |_, _, _| {});
    for view in views.last().expect("a view") {
        let siege = view
            .objects
            .iter()
            .find(|o| {
                o.zone == ZoneName::Battlefield && o.name.as_deref() == Some(HOLLOWMURK_SIEGE)
            })
            .expect("the stolen Siege");
        assert_ne!(siege.owner, siege.controller);
        assert_eq!(siege.chosen.as_deref(), Some("Sultai"));
    }
}

/// Declining the reveal still casts the spell. A Dragon on the table alone skips the offer.
#[test]
fn the_ordinary_cast_is_available_with_or_without_a_dragon_in_hand() {
    use vellum_cards::names::FOUL_TONGUE_INVOCATION;
    const HANDS: &[&[&str]] = &[
        &[FOUL_TONGUE_INVOCATION, ISLAND],
        &[FOUL_TONGUE_INVOCATION, SHIVAN_DRAGON],
    ];
    for &hand in HANDS {
        let mut play = play_attacked(&attacked(hand, &[SWAMP, SWAMP, SWAMP, DRAGON_HATCHLING]));
        let spell = play.named(FOUL_TONGUE_INVOCATION, ZoneName::Hand, Side::YOU)[0];
        play.on(spell);
        if hand.contains(&SHIVAN_DRAGON) {
            press(&mut play, "Decline");
        }
        assert!(play.decision().prompt.is(Purpose::Target));
        assert_eq!(
            play.named(FOUL_TONGUE_INVOCATION, ZoneName::Stack, Side::YOU)
                .len(),
            1
        );
    }
}

/// A Dragon on the table already grants the bonus, but cannot pay the reveal cost.
#[test]
fn a_reveal_cost_asks_for_the_only_dragon_in_hand() {
    use vellum_cards::names::FOUL_TONGUE_INVOCATION;
    use vellum_session::prompt::Click;
    use vellum_session::script::Subject;

    let board = attacked(
        &[FOUL_TONGUE_INVOCATION, SHIVAN_DRAGON, ISLAND],
        &[SWAMP, SWAMP, SWAMP, DRAGON_HATCHLING],
    );
    let mut play = play_attacked(&board);
    let spell = play.named(FOUL_TONGUE_INVOCATION, ZoneName::Hand, Side::YOU)[0];
    play.on(spell);
    assert_eq!(
        asked(&play),
        (
            "Reveal a Dragon card?".to_owned(),
            vec!["Reveal".to_owned(), "Decline".to_owned()]
        )
    );
    press(&mut play, "Reveal");
    play.click(Click::On {
        on: Subject::Player {
            player: Side::OPPONENT,
        },
    });
    if play.decision().prompt.is(Purpose::Target) {
        play.press(ButtonId::Confirm);
    }
    let prompt = &play.decision().prompt;
    assert!(prompt.is(Purpose::Choose), "{:?}", asked(&play));
    assert_eq!(english(&prompt.title), "Reveal a Dragon card.");
    assert_eq!(prompt.marks.len(), 1);
    assert!(matches!(&prompt.body, ShapeBody::Pick { tray, .. } if tray.is_empty()));
    let dragon = play.named(SHIVAN_DRAGON, ZoneName::Hand, Side::YOU)[0];
    assert!(play.on(dragon).is_some());
    assert!(
        play.decision()
            .prompt
            .buttons
            .iter()
            .any(|b| b.id == ButtonId::Cancel)
    );
    let opponent = play.game.opponent_view();
    assert!(
        !opponent
            .objects
            .iter()
            .any(|o| o.name.as_deref() == Some(SHIVAN_DRAGON))
    );
    play.view = play.game.cancel().unwrap();
    assert!(play.view.stack.is_empty());
    assert_eq!(
        play.named(FOUL_TONGUE_INVOCATION, ZoneName::Hand, Side::YOU)
            .len(),
        1
    );
}

#[test]
fn only_the_paid_dragon_is_shown_to_the_opponent() {
    use vellum_cards::names::FOUL_TONGUE_INVOCATION;
    use vellum_scenario::prelude::{ME, THEM};
    use vellum_session::script::Subject;

    const BOARD: Scenario = Scenario::new("One Dragon revealed, one kept private")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP; 3])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(
            P0,
            &[FOUL_TONGUE_INVOCATION, DRAGON_HATCHLING, SHIVAN_DRAGON],
        )
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            Action::Cast {
                player: P0,
                card: FOUL_TONGUE_INVOCATION,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets_player(THEM),
            ME.picks(SHIVAN_DRAGON),
            Resolve,
        ]);
    let frames = views(&BOARD, |_, _, _| {});
    for seat in [0, 1] {
        let mut shown = Vec::new();
        for frame in &frames {
            let view = &frame[seat];
            if seat == 1 {
                assert!(
                    !view
                        .objects
                        .iter()
                        .any(|o| o.name.as_deref() == Some(DRAGON_HATCHLING))
                );
            }
            for step in view
                .script
                .iter()
                .flat_map(|script| script.beats.iter().flatten())
            {
                if let Act::Showcase { object } = &step.act {
                    shown.push(object.name.as_deref());
                    let spell = view
                        .objects
                        .iter()
                        .find(|o| o.name.as_deref() == Some(FOUL_TONGUE_INVOCATION))
                        .expect("the revealed card's spell");
                    assert_eq!(step.cause, Some(Subject::Object { slot: spell.slot }));
                }
            }
        }
        if seat == 0 {
            assert!(shown.is_empty());
        } else {
            assert_eq!(shown, [Some(SHIVAN_DRAGON)]);
        }
    }
}

#[test]
fn cancelling_a_reveal_cost_keeps_both_matching_cards_hidden() {
    use vellum_cards::names::{CHAMPION_OF_DUSK, MISTWALKER, SADISTIC_SKYMARCHER};

    let board = Scenario::new("Cancel a reveal before paying the additional cost")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[SADISTIC_SKYMARCHER, CHAMPION_OF_DUSK, MISTWALKER])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::scenario(&board);
    let spell = play.named(SADISTIC_SKYMARCHER, ZoneName::Hand, Side::YOU)[0];
    let hidden = |play: &mut Play| {
        let view = play.game.opponent_view();
        let hand = view
            .objects
            .iter()
            .filter(|o| o.zone == ZoneName::Hand && o.owner == Side::OPPONENT && o.name.is_none());
        hand.count()
    };
    play.on(spell);
    assert!(play.decision().prompt.is(Purpose::CostChoice));
    play.press(ButtonId::Option { index: 0 });
    assert!(play.decision().prompt.is(Purpose::Choose));
    assert_eq!(play.decision().candidates.len(), 2);
    assert_eq!(hidden(&mut play), 2);
    play.view = play.game.cancel().unwrap();
    assert!(play.view.stack.is_empty());
    assert_eq!(hidden(&mut play), 3);
}

#[test]
fn the_only_elf_in_hand_still_waits_for_confirmation_and_can_be_cancelled() {
    let board = Scenario::new("A single Elf card to exile")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[CHAMPIONS_OF_THE_PERFECT, ELVISH_WARRIOR])
        .battlefield(P0, &[FOREST; 4])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::scenario(&board);
    let spell = play.named(CHAMPIONS_OF_THE_PERFECT, ZoneName::Hand, Side::YOU)[0];
    let elf = play.named(ELVISH_WARRIOR, ZoneName::Hand, Side::YOU)[0];
    play.on(spell);
    assert_eq!(asked(&play).1, ["Cancel", "Submit 0"]);
    assert!(play.on(elf).is_some());
    assert_eq!(asked(&play).1, ["Cancel", "Submit 1"]);
    play.view = play.game.cancel().unwrap();
    assert!(play.view.stack.is_empty());
    assert_eq!(play.named(ELVISH_WARRIOR, ZoneName::Hand, Side::YOU), [elf]);
    assert!(
        !play
            .game
            .opponent_view()
            .objects
            .iter()
            .any(|o| o.name.as_deref() == Some(ELVISH_WARRIOR))
    );
}

/// A hand pick stays private even after its outline turns gold. Only Submit pays the cost.
#[test]
fn behold_and_exile_names_the_payment_and_links_only_the_confirmed_elf() {
    let board = Scenario::new("Exile an Elf from hand or from play")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[CHAMPIONS_OF_THE_PERFECT, ELVISH_WARRIOR, FOREST])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, LLANOWAR_ELVES])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::scenario(&board);
    let spell = play.named(CHAMPIONS_OF_THE_PERFECT, ZoneName::Hand, Side::YOU)[0];
    let hand = play.named(ELVISH_WARRIOR, ZoneName::Hand, Side::YOU)[0];
    let field = play.named(LLANOWAR_ELVES, ZoneName::Battlefield, Side::YOU)[0];
    play.on(spell);
    let prompt = &play.decision().prompt;
    assert_eq!(english(&prompt.title), "Behold an Elf and exile it.");
    assert_eq!(
        play.named(CHAMPIONS_OF_THE_PERFECT, ZoneName::Stack, Side::YOU),
        [spell]
    );
    assert!(matches!(&prompt.body, ShapeBody::Pick { tray, .. } if tray.is_empty()));
    assert_eq!(prompt.marks.len(), 2);
    for slot in [hand, field] {
        assert!(
            prompt
                .marks
                .iter()
                .any(|m| m.on == card(slot) && m.mark == Mark::Eligible)
        );
    }
    assert!(play.on(hand).is_some());
    assert!(
        play.decision()
            .prompt
            .marks
            .iter()
            .any(|m| m.on == card(hand) && m.mark == Mark::Selected)
    );
    assert_eq!(asked(&play).1, ["Cancel", "Submit 1"]);
    let observer = play.game.opponent_view();
    assert!(!matches!(observer.status, Status::Deciding { .. }));
    assert!(
        !observer
            .objects
            .iter()
            .any(|o| o.name.as_deref() == Some(ELVISH_WARRIOR))
    );
    play.view = play.game.cancel().unwrap();
    assert!(play.view.stack.is_empty());
    assert_eq!(
        play.named(ELVISH_WARRIOR, ZoneName::Hand, Side::YOU),
        [hand]
    );
    play.on(spell);
    play.on(hand);
    play.press(ButtonId::Confirm);
    for view in [&play.view, &play.game.opponent_view()] {
        assert!(
            view.objects
                .iter()
                .any(|o| o.name.as_deref() == Some(ELVISH_WARRIOR)
                    && o.zone == ZoneName::Exile
                    && o.exiled_with == Some(spell))
        );
    }
    assert_eq!(
        play.named(LLANOWAR_ELVES, ZoneName::Battlefield, Side::YOU),
        [field]
    );
}

/// Naming Elf rules out the Bears. A single submission covers both zones.
#[test]
fn behold_two_confirms_both_objects_before_revealing_either() {
    use vellum_session::prompt::Click;
    let board = Scenario::new("Behold two Elves")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[CELESTIAL_REUNION, ELVISH_WARRIOR, GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST, FOREST, FOREST, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .library(P0, &[ELVISH_WARRIOR, FOREST, FOREST])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::scenario(&board);
    let spell = play.named(CELESTIAL_REUNION, ZoneName::Hand, Side::YOU)[0];
    let hand = play.named(ELVISH_WARRIOR, ZoneName::Hand, Side::YOU)[0];
    let field = play.named(LLANOWAR_ELVES, ZoneName::Battlefield, Side::YOU)[0];
    play.on(spell);
    press(&mut play, "Behold");
    play.click(Click::Number { n: 2, on: None });
    play.press(ButtonId::Confirm);
    let prompt = &play.decision().prompt;
    assert!(prompt.is(Purpose::CreatureType), "{}", play.prompt());
    assert!(
        prompt
            .buttons
            .iter()
            .any(|b| b.id == ButtonId::Cancel && b.enabled)
    );
    let ShapeBody::Catalog { entries, .. } = &prompt.body else {
        panic!("expected the type list, got {}", play.prompt());
    };
    assert_eq!(entries.len(), 2);
    let elf = entries
        .iter()
        .position(|name| english(name) == "Elf")
        .unwrap();
    play.click(Click::Entry {
        index: u16::try_from(elf).unwrap(),
    });
    play.press(ButtonId::Confirm);
    let prompt = &play.decision().prompt;
    assert!(prompt.is(Purpose::Behold), "{}", play.prompt());
    assert!(
        matches!(&prompt.body, ShapeBody::Pick { tray, least: 2, most: 2, .. } if tray.is_empty())
    );
    assert_eq!(prompt.marks.len(), 2);
    play.on(hand);
    assert!(
        play.decision()
            .prompt
            .buttons
            .iter()
            .any(|b| b.id == ButtonId::Confirm && !b.enabled)
    );
    play.on(field);
    assert_eq!(asked(&play).1, ["Cancel", "Submit 2"]);
    assert!(
        !play
            .game
            .opponent_view()
            .objects
            .iter()
            .any(|o| o.name.as_deref() == Some(ELVISH_WARRIOR))
    );
    play.press(ButtonId::Confirm);
    assert!(
        !play.decision().prompt.is(Purpose::Behold),
        "{}",
        play.prompt()
    );
    assert!(
        play.game
            .opponent_view()
            .objects
            .iter()
            .any(|o| o.zone == ZoneName::Hand && o.name.as_deref() == Some(ELVISH_WARRIOR))
    );
}
