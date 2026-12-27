//! Delayed triggered abilities with a stated duration ([`Effect::GrantTrigger`]; CR 603.7b):
//! "A delayed triggered ability will trigger only once—the next time its trigger event
//! occurs—unless it has a stated duration, such as “this turn.”" A test-only sorcery says
//! "Until your next turn, whenever a creature attacks you or a planeswalker you control, it
//! gets -1/-0 until end of turn," as Tamiyo, Seasoned Scholar's +2 does.
//!
//! [`Effect::GrantTrigger`]: vellum_card::Effect::GrantTrigger

use vellum_card::effect::build::{destroy, gain_life, grant_trigger, modify, that_card, you};
use vellum_card::{Duration, Modification, ObjectAbility};

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Subject, Trigger, TriggerEvent, Types};
use crate::facade::decision::Opt;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::profile::Breakpoint;
use crate::facade::replacement::event::{Recipient, Sink};
use crate::facade::state::{DelayedTrigger, TurnStep, Zone};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Large, Profile, Replay, Scratch, Step, apply, next,
};
use vellum_kernel::ids::{LargeCardIx, LargeSlot, SlotId as _};
use vellum_kernel::query::Copiable;
use vellum_kernel::zone::Place;

/// "Until your next turn, whenever a creature attacks you or a planeswalker you control, it
/// gets -1/-0 until end of turn", for no mana.
static WATCH: CardDef = vellum_card::definition::card(
    "Test Watch",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&grant_trigger(1)),
            Ability::triggered(
                &Trigger::of(
                    TriggerEvent::Attacks,
                    Subject::AttackingYouOrYourPlaneswalkers,
                )
                .until(Duration::UntilYourNextTurn),
            )
            .effect(&modify(
                that_card(),
                &[Modification::ModifyPt(-1, 0)],
                Duration::EndOfTurn,
            )),
        ])],
);

/// "Until end of turn, whenever a creature is dealt damage, you gain 1 life", for no mana.
static GAS: CardDef = vellum_card::definition::card(
    "Test Gas",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&grant_trigger(1)),
            Ability::triggered(
                &Trigger::is_dealt_damage(Subject::A(Filter::Types(Types::CREATURE)), false)
                    .until(Duration::EndOfTurn),
            )
            .effect(&gain_life(you(), 1)),
        ])],
);

static WALKER: CardDef = vellum_card::definition::card(
    "Test Walker",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::PLANESWALKER)
        .loyalty(4)],
);

/// "0: Until your next turn, whenever a creature deals combat damage to this planeswalker, destroy
/// that creature."
static GORGON: CardDef = vellum_card::definition::card(
    "Test Gorgon",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::PLANESWALKER)
        .loyalty(9)
        .abilities(&[
            Ability::loyalty(0).effect(&grant_trigger(1)),
            Ability::triggered(
                &Trigger::is_dealt_damage_by_each_source(Subject::This, true)
                    .until(Duration::UntilYourNextTurn),
            )
            .effect(&destroy(that_card())),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &WATCH, &WALKER, &GAS, &GORGON]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (6, BEAR.name),
    (2, WATCH.name),
    (2, WALKER.name),
    (1, GAS.name),
    (2, GORGON.name),
];

/// A game in the starting player's precombat main phase after they cast `watches` Test
/// Watches and each resolved.
fn watched(watches: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..watches {
        let watch = g.give(g.me, WATCH.name, Zone::Hand);
        g.pick(cast(watch));
        while !g.s.stack().is_empty() {
            g.choose(Choice(0));
        }
    }
    assert_eq!(g.s.delayed().len(), watches);
    g
}

/// Passes, declares no attackers and plays nothing until the turn after this one begins.
fn to_next_turn(g: &mut Game) {
    let active = g.s.turn().active();
    while g.s.turn().active() == active {
        g.decide();
        g.choose(Choice(0));
    }
}

/// Passes until the active player declares attackers, then declares `attackers`, each
/// attacking `target` (a planeswalker) if one is given, or the player otherwise.
fn attack(g: &mut Game, attackers: &[Slot], target: Option<Slot>) {
    while g.decide().kind != DecisionKind::Attacker {
        g.choose(Choice(0));
    }
    // The game stops with priority in the declare attackers step, where the triggers wait,
    // rather than passing for players who could only pass.
    g.s.set_profile(Profile {
        breakpoint: Some(Breakpoint {
            turn: g.s.turn().number(),
            step: TurnStep::DeclareAttackers,
        }),
        ..Profile::EXACT
    });
    // Identical attackers are offered one at a time, the first to enter the battlefield
    // first, so `attackers` comes in the order the creatures entered.
    for &attacker in attackers {
        g.pick(Opt::attack(attacker));
        if g.decide().kind == DecisionKind::AttackTarget {
            g.pick(Opt::Defender(target));
        }
    }
    // With every creature declared, "Done" is the only answer left, which is given for them.
    if g.decide().kind == DecisionKind::Attacker {
        g.pick(Opt::Done);
    }
    assert_eq!(g.s.turn().step(), TurnStep::DeclareAttackers);
}

/// The objects of the triggered abilities waiting or on the stack.
fn triggered_on(g: &Game) -> Vec<Slot> {
    let waiting = g.s.triggers().iter().map(|trigger| trigger.info.object);
    let stacked =
        g.s.stack()
            .iter()
            .filter_map(|entry| entry.info().map(|i| i.object));
    waiting
        .chain(stacked)
        .map(|object| object.expect("each trigger is about its attacker").slot)
        .collect()
}

/// Resolves everything waiting and on the stack.
fn resolve_all(g: &mut Game) {
    while !g.s.stack().is_empty() || !g.s.triggers().is_empty() {
        g.decide();
        g.choose(Choice(0));
    }
}

#[test]
fn each_creature_that_attacks_triggers_it_once_about_itself() {
    let mut g = watched(1);
    let bears: Vec<Slot> = (0..3)
        .map(|_| g.give(g.them, BEAR.name, Zone::Battlefield))
        .collect();
    to_next_turn(&mut g);
    attack(&mut g, &bears, None);
    let mut on = triggered_on(&g);
    on.sort_unstable();
    let mut expected = bears.clone();
    expected.sort_unstable();
    assert_eq!(on, expected, "one trigger for each attacker");
    resolve_all(&mut g);
    for &bear in &bears {
        assert_eq!(g.s.power(&g.t, bear), 1, "each attacker gets -1/-0");
    }
    assert_eq!(
        g.s.delayed().len(),
        1,
        "it lasts until its controller's next turn"
    );
}

#[test]
fn a_creature_attacking_a_planeswalker_of_its_controller_triggers_it() {
    let mut g = watched(1);
    let walker = g.give(g.me, WALKER.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    to_next_turn(&mut g);
    attack(&mut g, &[bear], Some(walker));
    assert_eq!(g.s.object(bear).attacked_planeswalker(), Some(walker));
    assert_eq!(triggered_on(&g), vec![bear]);
    resolve_all(&mut g);
    assert_eq!(g.s.power(&g.t, bear), 1);
}

#[test]
fn it_ends_as_its_controllers_next_turn_begins() {
    let mut g = watched(1);
    to_next_turn(&mut g);
    assert_eq!(
        g.s.delayed().len(),
        1,
        "the opponent's turn is not its controller's"
    );
    to_next_turn(&mut g);
    assert_eq!(g.s.turn().active(), g.me);
    assert!(g.s.delayed().is_empty());
}

#[test]
fn two_such_abilities_both_trigger() {
    let mut g = watched(2);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    to_next_turn(&mut g);
    attack(&mut g, &[bear], None);
    assert_eq!(triggered_on(&g), vec![bear, bear]);
    resolve_all(&mut g);
    assert_eq!(g.s.power(&g.t, bear), 0);
    assert_eq!(g.s.delayed().len(), 2);
}

/// A game after the starting player has used the ability of a Test Gorgon, which is returned.
fn guarded() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let gorgon = g.give(g.me, GORGON.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: gorgon,
        ability: ObjectAbility::own(0),
    });
    while !g.s.stack().is_empty() {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.delayed().len(), 1);
    (g, gorgon)
}

/// Answers every question with its first answer until the turn's postcombat main phase, with
/// nothing left to resolve.
fn finish_combat(g: &mut Game) {
    while g.s.turn().step() != TurnStep::PostcombatMain
        || !g.s.stack().is_empty()
        || !g.s.triggers().is_empty()
    {
        g.decide();
        g.choose(Choice(0));
    }
}

/// Two attackers damage the planeswalker at once, and each is a source of its own.
#[test]
fn each_creature_that_damages_the_planeswalker_is_destroyed() {
    let (mut g, gorgon) = guarded();
    let bears: Vec<Slot> = (0..2)
        .map(|_| g.give(g.them, BEAR.name, Zone::Battlefield))
        .collect();
    to_next_turn(&mut g);
    attack(&mut g, &bears, Some(gorgon));
    finish_combat(&mut g);
    for &bear in &bears {
        assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    }
    assert_eq!(g.s.object(gorgon).zone(), Zone::Battlefield);
    assert_eq!(g.s.delayed().len(), 1, "it has a duration");
}

/// Damage to its controller, to another planeswalker of the same name, or outside combat is no
/// combat damage dealt to it.
#[test]
fn a_creature_that_damages_anything_else_lives() {
    for other_walker in [false, true] {
        let (mut g, _) = guarded();
        let other = g.give(g.me, GORGON.name, Zone::Battlefield);
        let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
        to_next_turn(&mut g);
        attack(&mut g, &[bear], other_walker.then_some(other));
        finish_combat(&mut g);
        assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
    }
    let (mut g, gorgon) = guarded();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let (source, to) = (g.s.object_ref(bear), g.s.object_ref(gorgon));
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, Recipient::Permanent(to), 1, false)
        .unwrap();
    assert!(g.s.triggers().is_empty());
}

/// A planeswalker that left the battlefield and returned is a new object (CR 400.7), which the
/// ability is not about.
#[test]
fn a_planeswalker_that_left_and_returned_is_not_guarded() {
    let (mut g, gorgon) = guarded();
    for zone in [Zone::Exile, Zone::Battlefield] {
        g.s.move_object(&mut Sink::off(), gorgon, zone, Place::Top)
            .unwrap();
    }
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    to_next_turn(&mut g);
    attack(&mut g, &[bear], Some(gorgon));
    finish_combat(&mut g);
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
}

/// In the large layout three alike tokens are one stack. In combat each of them is a source of its
/// own share of the damage, so each triggers the ability once.
#[test]
fn each_token_of_a_stack_that_damages_the_planeswalker_triggers_it() {
    let (g, _) = guarded();
    let mut large = g.s.widen();
    let card = g.t.index_of::<LargeCardIx>(&BEAR).unwrap();
    let slot = LargeSlot::pool()
        .find(|&slot| large.object(slot).zone() == Zone::Nowhere)
        .expect("a free slot");
    large
        .make_token_stack(&g.t, slot, g.them, Copiable::of_card(card), 3)
        .unwrap();
    large
        .move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
        .unwrap();
    let mut x = Scratch::<Large>::new();
    crate::facade::continuous::layers::refresh(&mut large, &g.t, &mut x.events).unwrap();
    let walker = (large.battlefield().iter().copied())
        .find(|&slot| large.definition_name(&g.t, slot) == GORGON.name)
        .expect("the planeswalker");
    let (tokens, walker) = (large.object_ref(slot), large.object_ref(walker));
    let mut game = crate::facade::game::Game::new(&mut large, &g.t, &mut x.events);
    crate::facade::combat::damage::deal(&mut game, tokens, Recipient::Permanent(walker), 6, true)
        .unwrap();
    let waiting: Vec<(u64, i64)> = (large.triggers().iter())
        .map(|trigger| {
            (
                vellum_kernel::stacks::TriggerBatch::count(trigger.batch),
                vellum_kernel::Number::to_i64(trigger.info.amount),
            )
        })
        .collect();
    assert_eq!(waiting, vec![(3, 2)]);
}

/// In the large layout five alike tokens are one stack. Each is a creature of its own, so damage
/// dealt to each of them triggers the ability five times.
#[test]
fn each_token_of_a_stack_that_is_dealt_damage_triggers_it() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let gas = g.give(g.me, GAS.name, Zone::Hand);
    g.pick(cast(gas));
    while !g.s.stack().is_empty() {
        g.choose(Choice(0));
    }
    let (me, them) = (g.me, g.them);
    let mut large = g.s.widen();
    let card = g.t.index_of::<LargeCardIx>(&BEAR).unwrap();
    let slot = LargeSlot::pool()
        .find(|&slot| large.object(slot).zone() == Zone::Nowhere)
        .expect("a free slot");
    large
        .make_token_stack(&g.t, slot, them, Copiable::of_card(card), 5)
        .unwrap();
    large
        .move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
        .unwrap();
    let mut x = Scratch::<Large>::new();
    crate::facade::continuous::layers::refresh(&mut large, &g.t, &mut x.events).unwrap();
    let tokens = large.object_ref(slot);
    let mut game = crate::facade::game::Game::new(&mut large, &g.t, &mut x.events);
    crate::facade::combat::damage::deal(&mut game, tokens, Recipient::Permanent(tokens), 1, false)
        .unwrap();
    loop {
        match next(&mut large, &g.t, &mut x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Priority && large.stack().is_empty() => {
                break;
            }
            Step::Decide(_) => apply(&mut large, &g.t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
    let life = vellum_kernel::Number::to_i64(large.player(me).life());
    assert_eq!(life, 25, "one trigger for each token");
}

/// The duration lives in the card's trigger, so an entry of the delayed-trigger store holds
/// no expiry: its size is what it was before abilities with a duration waited there.
#[test]
fn an_entry_of_the_delayed_trigger_store_holds_no_expiry() {
    assert_eq!(size_of::<DelayedTrigger>(), DELAYED_TRIGGER_BYTES);
}

const DELAYED_TRIGGER_BYTES: usize = 16;
