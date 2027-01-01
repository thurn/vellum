//! Echo ([`Ability::echo`]): the first upkeep after a permanent came under its controller's
//! control asks them to pay its echo cost or sacrifice it, and no later upkeep asks again.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use super::events::with_game;
use crate::facade::continuous;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::Duration;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Profile};
use vellum_kernel::memos::ObjectMarks;

/// A 2/2 with "Echo {1}".
static ECHOER: CardDef = card(
    "Test Echoer",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::echo(ManaCost::generic(1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 with nothing, whose controller gains control of permanents in the tests.
static THIEF: CardDef = card(
    "Test Echo Thief",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "You may pay {0} rather than pay the echo cost for permanents you control."
static SKIN: CardDef = card(
    "Test Skin",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::EchoCostZero,
            when: When::AsUsual,
        })])],
);

/// "This gets +1/+1 for each unspent white mana you have."
static HOARDER: CardDef = card(
    "Test Hoarder",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&WHITE_HELD, &WHITE_HELD)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const WHITE_HELD: Amount = Amount::UnspentManaOf(Players::You, ManaColor::White);

static CARDS: CardTable = CardTable::new(&[&LAND, &ECHOER, &THIEF, &SKIN, &HOARDER]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Echoer"),
    (2, "Test Echo Thief"),
    (1, "Test Skin"),
    (1, "Test Hoarder"),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [g.me, g.them] {
        for _ in 0..2 {
            g.give(player, LAND.name, Zone::Battlefield);
        }
    }
    g
}

/// Puts an Echoer of `player`'s onto the battlefield as an effect would, so that it enters.
fn enter(g: &mut Game, player: crate::facade::Seat) -> Slot {
    let slot = g.give(player, ECHOER.name, Zone::Hand);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        slot,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    slot
}

/// Passes priority until `player`'s next upkeep asks to pay an echo cost, which it returns.
/// None if that upkeep ends without asking.
fn next_upkeep_question(g: &mut Game, player: crate::facade::Seat) -> Option<Decision> {
    let turn = g.s.turn().number();
    loop {
        let d = g.decide();
        if d.kind == DecisionKind::YesNo {
            assert_eq!(d.prompt.purpose, Purpose::UnlessPays, "{d:?}");
            assert_eq!(d.player, player, "{d:?}");
            return Some(d);
        }
        let past = g.s.turn().number() > turn
            && g.s.turn().active() == player
            && g.s.turn().step() > TurnStep::Upkeep;
        if past {
            return None;
        }
        // A pass, or no attack.
        g.choose(Choice(0));
    }
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

#[test]
fn echo_asks_at_the_first_upkeep_only_and_paying_keeps_the_permanent() {
    let mut g = game();
    let me = g.me;
    let echoer = enter(&mut g, me);
    assert!(g.s.marks(echoer).contains(ObjectMarks::ECHO_DUE));

    let d = next_upkeep_question(&mut g, me).expect("the first upkeep asks for the echo cost");
    assert_eq!(d.prompt.cost, ManaCost::generic(1));
    g.pick(Opt::Yes);
    assert_eq!(zone(&g, echoer), Zone::Battlefield);

    assert!(
        next_upkeep_question(&mut g, me).is_none(),
        "the upkeep after asks nothing"
    );
    assert_eq!(zone(&g, echoer), Zone::Battlefield);
    assert!(!g.s.marks(echoer).contains(ObjectMarks::ECHO_DUE));
}

#[test]
fn declining_the_echo_cost_sacrifices_the_permanent() {
    let mut g = game();
    let me = g.me;
    let echoer = enter(&mut g, me);
    next_upkeep_question(&mut g, me).expect("the first upkeep asks for the echo cost");
    g.pick(Opt::No);
    assert_eq!(zone(&g, echoer), Zone::Graveyard);
}

#[test]
fn a_permanent_that_changes_control_owes_echo_to_its_new_controller() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let echoer = enter(&mut g, me);
    next_upkeep_question(&mut g, me).expect("the first upkeep asks for the echo cost");
    g.pick(Opt::Yes);
    while g.s.turn().step() == TurnStep::Upkeep {
        g.decide();
        g.choose(Choice(0));
    }
    assert!(!g.s.marks(echoer).contains(ObjectMarks::ECHO_DUE));

    // Their player gains control of it during my turn, as a resolving ability would.
    let thief = g.give(them, THIEF.name, Zone::Battlefield);
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let stolen = g.s.object_ref(echoer);
    with_game(&g.t, &mut g.s, &mut g.x, thief, |game, resolution| {
        let stolen = game.state().permanent(stolen).unwrap();
        continuous::gain_control(game, resolution, stolen, Duration::Indefinite).unwrap();
    });
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.controller(echoer), them);
    assert!(g.s.marks(echoer).contains(ObjectMarks::ECHO_DUE));

    let d = next_upkeep_question(&mut g, them).expect("its new controller's upkeep asks");
    assert_eq!(d.player, them);
    g.pick(Opt::No);
    assert_eq!(zone(&g, echoer), Zone::Graveyard);
}

#[test]
fn a_permanent_that_enters_during_its_controllers_upkeep_owes_echo_at_the_next() {
    let mut g = game();
    let me = g.me;
    g.at(me, TurnStep::Upkeep);
    let echoer = enter(&mut g, me);
    // This upkeep began before it came under my control, so its ability did not trigger; the
    // mark stays as the upkeep ends.
    let turn = g.s.turn().number();
    while g.s.turn().number() == turn {
        let d = g.decide();
        assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
        g.choose(Choice(0));
    }
    assert!(g.s.marks(echoer).contains(ObjectMarks::ECHO_DUE));
    next_upkeep_question(&mut g, me).expect("my next upkeep asks for the echo cost");
    g.pick(Opt::Yes);
    assert_eq!(zone(&g, echoer), Zone::Battlefield);
}

/// The player is asked for {0} and then, after a no, for the echo cost itself.
#[test]
fn zero_may_be_paid_rather_than_the_echo_cost() {
    for (answers, stays, tapped) in [
        (&[Opt::Yes][..], true, false),
        (&[Opt::No, Opt::Yes], true, true),
        (&[Opt::No, Opt::No], false, false),
    ] {
        let mut g = game();
        let me = g.me;
        g.give(me, SKIN.name, Zone::Battlefield);
        let echoer = enter(&mut g, me);
        let first = next_upkeep_question(&mut g, me).expect("the upkeep asks");
        assert_eq!(first.prompt.cost, ManaCost::generic(0));
        for (i, &answer) in answers.iter().enumerate() {
            let d = g.current();
            assert_eq!(d.kind, DecisionKind::YesNo);
            assert_eq!(d.prompt.cost, ManaCost::generic(u8::from(i == 1)));
            g.pick(answer);
        }
        assert_eq!(zone(&g, echoer) == Zone::Battlefield, stays);
        let paid = (g.s.battlefield().iter()).any(|&slot| g.s.object(slot).is_tapped());
        assert_eq!(paid, tapped);
    }
}

#[test]
fn an_opponents_permission_to_pay_zero_is_not_yours() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(them, SKIN.name, Zone::Battlefield);
    enter(&mut g, me);
    let d = next_upkeep_question(&mut g, me).expect("the upkeep asks");
    assert_eq!(d.prompt.cost, ManaCost::generic(1));
}

#[test]
fn echo_renders_the_keyword_and_its_reminder() {
    assert_eq!(
        vellum_card_text::render_face(&ECHOER, vellum_card::FaceIx::FRONT),
        "Echo {1} (At the beginning of your upkeep, if this came under your control since the \
         beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"
    );
}

#[test]
fn mana_emptying_as_the_upkeep_ends_leaves_a_new_echo_permanent_owing() {
    let mut g = game();
    let me = g.me;
    g.give(me, HOARDER.name, Zone::Battlefield);
    enter(&mut g, me);
    next_upkeep_question(&mut g, me).expect("the first upkeep asks for the echo cost");
    g.pick(Opt::Yes);
    // It enters during the upkeep, so it still owes as that upkeep ends.
    let late = enter(&mut g, me);
    let added = g.s.add_mana(me, None, ManaColor::White, 1).unwrap();
    g.x.events.push(added);
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    while g.s.turn().step() == TurnStep::Upkeep {
        g.decide();
        g.choose(Choice(0));
    }
    assert!(g.s.marks(late).contains(ObjectMarks::ECHO_DUE));
}
