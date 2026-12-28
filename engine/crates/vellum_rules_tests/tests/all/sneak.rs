//! Sneak (CR 702.190) with test-only cards: cast for its sneak cost only in its caster's
//! declare blockers step, returning an unblocked attacker, and a permanent spell entering
//! tapped and attacking what that attacker attacked.

use vellum_card::effect::build::{gain_life, you};

use super::LAND;
use super::cast::{Game, index_of, object_index};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, CostKeyword, Face, FaceIx, ManaCost, Purpose,
    Trigger, Types,
};
use crate::facade::ids::Slot;
use crate::facade::state::{AttackTarget, Tracker, TurnStep, Zone};
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// A 3/3 creature for {4} with "Sneak {1}" and "Whenever this creature attacks, you gain 1
/// life."
static SNEAKER: CardDef = vellum_card::card(
    "Test Sneaker",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(4),
        power: Some(3),
        toughness: Some(3),
        casting: &[CastingOption::keyed(
            CostKeyword::Sneak,
            ManaCost::generic(1),
        )],
        abilities: &[Ability::triggered(&Trigger::ATTACKS).effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A sorcery for {4} with "Sneak {1}" and "You gain 3 life."
static TECHNIQUE: CardDef = vellum_card::card(
    "Test Sneak Technique",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(4),
        casting: &[CastingOption::keyed(
            CostKeyword::Sneak,
            ManaCost::generic(1),
        )],
        abilities: &[Ability::spell().effect(&gain_life(you(), 3))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A noncreature artifact for {4} with "Sneak {1}".
static RELIC: CardDef = vellum_card::card(
    "Test Sneak Relic",
    &[Face {
        types: Types::ARTIFACT,
        cost: ManaCost::generic(4),
        casting: &[CastingOption::keyed(
            CostKeyword::Sneak,
            ManaCost::generic(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A vanilla 2/2 for {1}.
static BEAR: CardDef = vellum_card::card(
    "Test Sneak Bear",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A planeswalker with 5 loyalty.
static WALKER: CardDef = vellum_card::card(
    "Test Sneak Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(5),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SNEAKER, &TECHNIQUE, &RELIC, &BEAR, &WALKER]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (4, SNEAKER.name),
    (4, TECHNIQUE.name),
    (2, RELIC.name),
    (6, BEAR.name),
    (2, WALKER.name),
];

/// The sneak way, the one option each face lists.
const SNEAK: Castings = Castings::only(0);

/// A cast of `slot` for its sneak cost.
const fn sneak(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: SNEAK,
    }
}

/// A game at P0's beginning of combat with one land, so that a {4} spell is cast only for its
/// sneak cost of {1}.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.at(g.me, TurnStep::BeginningOfCombat);
    g
}

/// Plays on to the first priority decision in `step`, declaring `attacks` (each attacker
/// and the planeswalker it attacks, if any) and `blocks` (each blocker and its attacker).
pub(super) fn play_to(
    g: &mut Game,
    step: TurnStep,
    attacks: &[(Slot, Option<Slot>)],
    blocks: &[(Slot, Slot)],
) {
    let (mut attacked, mut blocked) = (0, 0);
    loop {
        let d = g.current();
        match d.kind {
            DecisionKind::Priority if g.s.turn().step() == step => return,
            DecisionKind::Priority => g.choose(index_of(&d, Opt::Pass).expect("a pass")),
            DecisionKind::Attacker => match attacks.get(attacked) {
                Some(&(slot, _)) => g.pick(Opt::attack(slot)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::AttackTarget => {
                g.pick(Opt::Defender(attacks[attacked].1));
                attacked += 1;
            }
            DecisionKind::Blocker => match blocks.get(blocked) {
                Some(&(defender, _)) => g.pick(Opt::Block(defender)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => {
                g.pick_object(blocks[blocked].1);
                blocked += 1;
            }
            _ => panic!("unexpected {d:?}"),
        }
        // An attacker with nothing to choose but the player is declared without a target
        // decision.
        if d.kind == DecisionKind::Attacker
            && attacked < attacks.len()
            && g.current().kind != DecisionKind::AttackTarget
            && g.s.object(attacks[attacked].0).is_attacking()
        {
            attacked += 1;
        }
        if d.kind == DecisionKind::Blocker
            && blocked < blocks.len()
            && g.current().kind != DecisionKind::BlockTarget
            && g.s.object(blocks[blocked].0).is_blocking()
        {
            blocked += 1;
        }
    }
}

/// Whether the current decision offers `spell`'s sneak cast.
fn offered(g: &mut Game, spell: Slot) -> bool {
    index_of(&g.current(), sneak(spell)).is_some()
}

/// Casts `spell` for its sneak cost, returning `returned`, up to its caster's priority with
/// the spell on the stack.
fn cast_sneaking(g: &mut Game, spell: Slot, returned: Slot) {
    g.pick(sneak(spell));
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        if d.kind == DecisionKind::ChooseObject {
            assert_eq!(d.prompt.purpose, Purpose::ReturnToHandCost);
            g.pick_object(returned);
        } else {
            g.choose(Choice(0));
        }
    }
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(g.s.object(returned).zone(), Zone::Hand);
}

#[test]
fn a_game_with_sneak_has_its_capability() {
    assert!(game().t.can(Capability::SneakWindow));
}

#[test]
fn sneak_is_offered_only_in_the_declare_their_bears_step_with_an_unblocked_attacker() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    // A creature unlike the bear, so the two are not one option.
    let blocked = g.give(me, SNEAKER.name, Zone::Battlefield);
    let their_bear = g.give(them, BEAR.name, Zone::Battlefield);
    let spell = g.give(me, TECHNIQUE.name, Zone::Hand);
    assert!(!offered(&mut g, spell), "the beginning of combat");
    play_to(
        &mut g,
        TurnStep::DeclareAttackers,
        &[(bear, None), (blocked, None)],
        &[],
    );
    assert!(!offered(&mut g, spell), "the declare attackers step");
    play_to(
        &mut g,
        TurnStep::DeclareBlockers,
        &[],
        &[(their_bear, blocked)],
    );
    assert!(offered(&mut g, spell));
    // Only the unblocked attacker may be returned, so it is, with no question asked.
    cast_sneaking(&mut g, spell, bear);
    assert_eq!(g.s.object(blocked).zone(), Zone::Battlefield);
}

#[test]
fn the_returned_creature_is_chosen_among_the_unblocked_attackers() {
    let mut g = game();
    let me = g.me;
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let other = g.give(me, SNEAKER.name, Zone::Battlefield);
    let spell = g.give(me, TECHNIQUE.name, Zone::Hand);
    play_to(
        &mut g,
        TurnStep::DeclareBlockers,
        &[(bear, None), (other, None)],
        &[],
    );
    g.pick(sneak(spell));
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::ReturnToHandCost);
    assert!(object_index(&d, bear).is_some());
    assert!(object_index(&d, other).is_some());
    g.pick_object(other);
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.object(other).zone(), Zone::Hand);
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
}

#[test]
fn sneak_is_not_offered_with_only_blocked_attackers() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let blocker = g.give(them, BEAR.name, Zone::Battlefield);
    let spell = g.give(me, TECHNIQUE.name, Zone::Hand);
    play_to(
        &mut g,
        TurnStep::DeclareBlockers,
        &[(bear, None)],
        &[(blocker, bear)],
    );
    assert!(!offered(&mut g, spell));
}

#[test]
fn sneak_is_not_offered_in_a_main_phase() {
    let mut g = game();
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let spell = g.give(g.me, TECHNIQUE.name, Zone::Hand);
    g.at(g.me, TurnStep::PrecombatMain);
    assert!(!offered(&mut g, spell));
}

#[test]
fn sneak_is_not_offered_in_an_opponents_declare_blockers_step() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, LAND.name, Zone::Battlefield);
    let attacker = g.give(them, BEAR.name, Zone::Battlefield);
    let spell = g.give(me, TECHNIQUE.name, Zone::Hand);
    g.at(them, TurnStep::BeginningOfCombat);
    play_to(&mut g, TurnStep::DeclareBlockers, &[(attacker, None)], &[]);
    // The active player passes; P0 has priority in the opponent's declare blockers step.
    let d = g.current();
    g.choose(index_of(&d, Opt::Pass).expect("a pass"));
    assert_eq!(g.s.turn().step(), TurnStep::DeclareBlockers);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(!offered(&mut g, spell));
}

#[test]
fn a_sneak_sorcery_is_cast_at_instant_speed_in_the_window() {
    let mut g = game();
    let me = g.me;
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let spell = g.give(me, TECHNIQUE.name, Zone::Hand);
    play_to(&mut g, TurnStep::DeclareBlockers, &[(bear, None)], &[]);
    cast_sneaking(&mut g, spell, bear);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 23);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

#[test]
fn a_sneak_creature_enters_tapped_and_attacking_the_same_player_without_attacking() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let spell = g.give(me, SNEAKER.name, Zone::Hand);
    play_to(&mut g, TurnStep::DeclareBlockers, &[(bear, None)], &[]);
    cast_sneaking(&mut g, spell, bear);
    g.pass_both();
    let o = g.s.object(spell);
    assert_eq!(o.zone(), Zone::Battlefield);
    assert!(o.is_tapped());
    assert_eq!(o.attack_target(), Some(AttackTarget::Player(them)));
    // It was never declared as an attacker (see CR 508.4): its attack trigger did not
    // trigger, and it did not attack this turn.
    assert_eq!(g.s.player(me).life(), 20);
    assert!(!g.s.tracked(Tracker::AttackedThisTurn, spell));
    play_to(&mut g, TurnStep::PostcombatMain, &[], &[]);
    assert_eq!(g.s.player(them).life(), 17);
}

#[test]
fn a_sneak_creature_attacks_the_planeswalker_the_returned_creature_attacked() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let walker = g.give(them, WALKER.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let spell = g.give(me, SNEAKER.name, Zone::Hand);
    play_to(
        &mut g,
        TurnStep::DeclareBlockers,
        &[(bear, Some(walker))],
        &[],
    );
    cast_sneaking(&mut g, spell, bear);
    g.pass_both();
    assert_eq!(
        g.s.object(spell).attack_target(),
        Some(AttackTarget::Planeswalker(walker))
    );
    play_to(&mut g, TurnStep::PostcombatMain, &[], &[]);
    assert_eq!(g.s.player(them).life(), 20);
    let loyalty =
        g.s.counters_of(walker, crate::facade::state::CounterKind::Loyalty);
    assert_eq!(vellum_kernel::Number::to_i64(loyalty), 2);
}

#[test]
fn a_sneak_creature_attacks_nothing_once_that_planeswalker_has_left() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let walker = g.give(them, WALKER.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let spell = g.give(me, SNEAKER.name, Zone::Hand);
    play_to(
        &mut g,
        TurnStep::DeclareBlockers,
        &[(bear, Some(walker))],
        &[],
    );
    cast_sneaking(&mut g, spell, bear);
    // The planeswalker leaves while the spell is on the stack (see CR 508.4a).
    crate::facade::replacement::event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        walker,
        Zone::Graveyard,
        crate::facade::replacement::event::Reason::Effect,
    )
    .unwrap();
    g.pass_both();
    let o = g.s.object(spell);
    assert_eq!(o.zone(), Zone::Battlefield);
    assert!(o.is_tapped());
    assert!(!o.is_attacking());
}

#[test]
fn a_noncreature_sneak_permanent_enters_tapped_and_out_of_combat() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let spell = g.give(g.me, RELIC.name, Zone::Hand);
    play_to(&mut g, TurnStep::DeclareBlockers, &[(bear, None)], &[]);
    cast_sneaking(&mut g, spell, bear);
    g.pass_both();
    let o = g.s.object(spell);
    assert_eq!(o.zone(), Zone::Battlefield);
    assert!(o.is_tapped());
    assert!(!o.is_attacking());
}
