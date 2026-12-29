//! The order of the copies of one spell that each have a target of their own, answered by clicks
//! alone: the row lists the copies by their targets, and the button puts them on the stack.

use vellum_cards::names::{
    FLUSTERSTORM, FOREST, GIANT_GROWTH, GRIZZLY_BEARS, ISLAND, LIGHTNING_BOLT, LLANOWAR_ELVES,
    MOTHER_OF_RUNES, MOUNTAIN, PLAINS, RADIATE, ZADA_HEDRON_GRINDER,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::StopsSetting;
use vellum_session::prompt::{ButtonId, Click};
use vellum_session::protocol::{Candidate, ObjectId, Side, StackItem, TargetRef, ZoneName};
use vellum_session::script::{Follow, Subject};

use crate::play::Play;

/// The human's Zada beside other creatures of theirs, with Giant Growth to cast.
const fn zada(name: &'static str, creatures: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, creatures)
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
}

const FULL_CONTROL: StopsSetting = StopsSetting {
    full_control: true,
    ..StopsSetting::SMART
};

/// Three creatures that differ, so the order of their copies matters.
const THREE: Scenario = zada(
    "three copies to order",
    &[
        ZADA_HEDRON_GRINDER,
        GRIZZLY_BEARS,
        LLANOWAR_ELVES,
        MOTHER_OF_RUNES,
        FOREST,
    ],
);

/// Two creatures that are alike, and one that differs from them.
const ALIKE: Scenario = zada(
    "two alike and one other",
    &[
        ZADA_HEDRON_GRINDER,
        GRIZZLY_BEARS,
        GRIZZLY_BEARS,
        LLANOWAR_ELVES,
        FOREST,
    ],
);

/// Casts Giant Growth on Zada and passes priority to the question of the copies' order.
fn to_the_order(scenario: &Scenario) -> Play {
    let mut play = Play::scenario(scenario);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    let zada = yours(&play, ZADA_HEDRON_GRINDER)[0];
    play.choose(|c| *c == Candidate::Object { slot: zada });
    while play.decision().prompt.is(Purpose::Priority) {
        play.choose(|c| *c == Candidate::Pass);
    }
    assert!(play.decision().prompt.is(Purpose::CopyTargetOrder));
    // So that the copies stay on the stack, where nobody has anything to do but pass.
    play.view = play.game.set_stops(FULL_CONTROL).unwrap();
    play
}

fn yours(play: &Play, name: &str) -> Vec<ObjectId> {
    play.named(name, ZoneName::Battlefield, Side::YOU)
}

/// What the spells on the stack target, from the bottom up.
fn targets(play: &Play) -> Vec<ObjectId> {
    (play.view.stack.iter())
        .filter_map(|item| match item {
            StackItem::Spell { targets, .. } => match targets.first() {
                Some(TargetRef::Object { slot }) => Some(*slot),
                _ => None,
            },
            StackItem::Ability { .. } => None,
        })
        .collect()
}

#[test]
fn copies_are_ordered_by_a_drop_and_go_on_the_stack_at_one_press() {
    let mut play = to_the_order(&THREE);
    // The items are the decision's candidates, which are numbered by slot, in the order they
    // entered the battlefield: the Bears, the Elves and Mother of Runes.
    let opened = play.prompt();
    assert!(
        opened.starts_with("order copy-target-order: Order Copies\norder a0 a2 a1\n"),
        "{opened}"
    );
    // The copy for the first creature to the end: it resolves last.
    let moved = play
        .click(Click::Drop {
            on: Subject::Ability { id: 0 },
            pile: 0,
            at: 3,
        })
        .unwrap();
    assert!(moved.contains("order a2 a1 a0\n"), "{moved}");
    let [zada, bears, elves, mother] = [
        ZADA_HEDRON_GRINDER,
        GRIZZLY_BEARS,
        LLANOWAR_ELVES,
        MOTHER_OF_RUNES,
    ]
    .map(|name| yours(&play, name)[0]);
    play.press(ButtonId::Confirm);
    assert!(play.decision().prompt.is(Purpose::Priority));
    assert_eq!(targets(&play), [zada, bears, mother, elves]);
}

#[test]
fn creatures_that_are_alike_each_have_a_place_in_the_order() {
    let mut play = to_the_order(&ALIKE);
    assert!(
        play.prompt().contains("order a0 a2 a1\n"),
        "{}",
        play.prompt()
    );
    // The Elves' copy, the last to resolve as the prompt opens, goes on the stack first. The two
    // left are alike, so the engine asks no more.
    play.press(ButtonId::Confirm);
    assert!(play.decision().prompt.is(Purpose::Priority));
    let bears = yours(&play, GRIZZLY_BEARS);
    let elves = yours(&play, LLANOWAR_ELVES)[0];
    let on_stack = targets(&play);
    assert_eq!(on_stack[1], elves);
    assert_eq!(on_stack.len(), 4);
    assert!(bears.iter().all(|bear| on_stack[2..].contains(bear)));
}

/// Two spells on Zada in turn. The first order leaves two creatures that are alike, which the
/// engine doesn't ask about, and nothing is picked for them in the second order.
#[test]
fn an_order_that_ends_early_leaves_no_pick_for_the_next_one() {
    const TWICE: Scenario = zada(
        "two spells copied",
        &[
            ZADA_HEDRON_GRINDER,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            LLANOWAR_ELVES,
            FOREST,
            FOREST,
        ],
    )
    .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH]);
    let mut play = Play::scenario(&TWICE);
    let zada = yours(&play, ZADA_HEDRON_GRINDER)[0];
    play.view = play.game.set_stops(FULL_CONTROL).unwrap();
    for _ in 0..2 {
        play.choose(|c| matches!(c, Candidate::Cast { .. }));
        play.choose(|c| *c == Candidate::Object { slot: zada });
    }
    // From here every priority passes by itself, as nobody can act.
    play.view = play.game.set_stops(StopsSetting::SMART).unwrap();
    for _ in 0..2 {
        while play.decision().prompt.is(Purpose::Priority) {
            play.choose(|c| *c == Candidate::Pass);
        }
        assert!(play.decision().prompt.is(Purpose::CopyTargetOrder));
        assert_eq!(play.decision().candidates.len(), 3);
        play.press(ButtonId::Confirm);
    }
}

/// Radiate copies a spell for players too, whose copies are ordered among those for permanents.
#[test]
fn copies_for_players_have_a_place_in_the_order() {
    const BOLTED: Scenario = Scenario::new("a Bolt copied for a creature and a player")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[LIGHTNING_BOLT, RADIATE])
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                LLANOWAR_ELVES,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6]);
    let mut play = Play::scenario(&BOLTED);
    play.view = play.game.set_stops(FULL_CONTROL).unwrap();
    let cast = |play: &mut Play, name: &str| {
        let card = play.named(name, ZoneName::Hand, Side::YOU)[0];
        play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == card));
    };
    cast(&mut play, LIGHTNING_BOLT);
    play.choose(|c| {
        *c == Candidate::Player {
            player: Side::OPPONENT,
        }
    });
    cast(&mut play, RADIATE);
    while !play.decision().prompt.is(Purpose::CopyTargetOrder) {
        play.choose(|c| matches!(c, Candidate::Pass | Candidate::Object { .. }));
    }
    // The copy for the player resolves first, then those for the Bears and the Elves.
    let opened = play.prompt();
    assert!(opened.contains("order a0 a2 a1\n"), "{opened}");
    let moved = play
        .click(Click::Drop {
            on: Subject::Ability { id: 0 },
            pile: 0,
            at: 2,
        })
        .unwrap();
    assert!(moved.contains("order a2 a0 a1\n"), "{moved}");
    let [bears, elves] = [GRIZZLY_BEARS, LLANOWAR_ELVES].map(|name| yours(&play, name)[0]);
    play.press(ButtonId::Confirm);
    assert!(play.decision().prompt.is(Purpose::Priority));
    let aims: Vec<_> = (play.view.stack.iter())
        .filter_map(|item| match item {
            StackItem::Spell { targets, .. } => targets.first().cloned(),
            StackItem::Ability { .. } => None,
        })
        .collect();
    assert_eq!(aims.len(), 4);
    assert_eq!(aims[1], TargetRef::Object { slot: elves });
    assert!(matches!(aims[2], TargetRef::Player { .. }), "{aims:?}");
    assert_eq!(aims[3], TargetRef::Object { slot: bears });
}

/// Two storm copies share a batch until the first copy asks for its own payment.
#[test]
fn a_paused_spell_copy_has_its_own_slot_in_both_views() {
    const STORM: Scenario = Scenario::new("Flusterstorm copies ask for payment")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, FLUSTERSTORM])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, ISLAND, ISLAND])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6]);

    let mut play = Play::large(&STORM);
    play.view = play.game.set_stops(FULL_CONTROL).unwrap();
    for _ in 0..2 {
        let bolt = play.named(LIGHTNING_BOLT, ZoneName::Hand, Side::YOU)[0];
        play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == bolt));
        play.choose(|c| {
            *c == Candidate::Player {
                player: Side::OPPONENT,
            }
        });
    }
    let bolt = play.named(LIGHTNING_BOLT, ZoneName::Stack, Side::YOU)[0];
    let storm = play.named(FLUSTERSTORM, ZoneName::Hand, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == storm));
    play.choose(|c| *c == Candidate::Object { slot: bolt });

    let mut follower = Follow::default();
    follower.play(&play.game.opponent_view()).unwrap();
    let opponent = loop {
        if play.decision().prompt.is(Purpose::Retarget) {
            let keep = play.decision().candidates[0].option.clone();
            play.choose(|c| *c == keep);
        } else {
            assert!(play.decision().prompt.is(Purpose::Priority));
            play.choose(|c| *c == Candidate::Pass);
        }
        let view = play.game.opponent_view();
        follower.play(&view).unwrap();
        if play.decision().prompt.is(Purpose::UnlessPays) {
            break view;
        }
    };
    let script = opponent.script.as_ref().expect("the opponent's script");
    assert!(script.reset.is_none());

    let copies = |view: &vellum_session::PlayerView| {
        view.stack_with_resolving()
            .filter_map(|item| match item {
                StackItem::Spell {
                    slot,
                    count,
                    targets,
                    ..
                } if *slot != storm && targets.as_slice() == [TargetRef::Object { slot: bolt }] => {
                    Some((*slot, *count))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let watched = copies(&opponent);
    assert_eq!(copies(&play.view), watched);
    let [(waiting, 1), (resolving, 1)] = watched.as_slice() else {
        panic!("expected one waiting copy and one resolving copy: {watched:?}");
    };
    assert_ne!(waiting, resolving);
}
