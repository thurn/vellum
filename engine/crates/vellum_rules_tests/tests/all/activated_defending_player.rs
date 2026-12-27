//! An activated ability whose target the defending player controls, to activate only while its
//! source is attacking (see CR 508.5), with test-only cards.

use vellum_card::effect::build::{copy_spell_keeping_targets, creature, destroy, target, this};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Condition, Cost, Effect, Face, Filter, ManaCost, Players, Recipients,
    TargetKind, TargetSpec, Types,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    Candidates, CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Layout, Opt,
    Profile, Replay, Scratch, State, Step, apply, next,
};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 2)],
);
static OX: CardDef = card(
    "Test Ox",
    &[FREE.types(Types::CREATURE).power_toughness(2, 3)],
);
static DRAGON: CardDef = card(
    "Test Dragon",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(&[Ability::activated(Cost::mana(ManaCost::NONE))
            .only_if(&Condition::Is(this(), Filter::Attacking))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::DefendingPlayer),
            ])))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            })])],
);
static WALKER: CardDef = card(
    "Test Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(5),
        ..FREE
    }],
);
static REMOVAL: CardDef = card(
    "Test Removal",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);
static COPIER: CardDef = card(
    "Test Copier",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Ability, Filter::All(&[])))
        .effect(&copy_spell_keeping_targets(target()))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &OX, &DRAGON, &WALKER, &REMOVAL, &COPIER]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (6, BEAR.name),
    (2, OX.name),
    (2, DRAGON.name),
    (2, WALKER.name),
    (2, REMOVAL.name),
    (2, COPIER.name),
];

const PING: ObjectAbility = ObjectAbility::own(0);

/// Declares `dragon` attacking, `walker` if one is named, and stops with priority in the
/// declare attackers step.
fn attack(g: &mut Game, dragon: Slot, walker: Option<Slot>) {
    g.at(g.me, TurnStep::BeginningOfCombat);
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Priority if g.s.turn().step() == TurnStep::DeclareAttackers => break,
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker if g.s.object(dragon).is_attacking() => g.pick(Opt::Done),
            DecisionKind::Attacker => g.pick(Opt::attack(dragon)),
            DecisionKind::AttackTarget => g.pick(Opt::Defender(walker)),
            other => panic!("unexpected {other:?}"),
        }
    }
}

fn offers_ping(g: &mut Game, dragon: Slot) -> bool {
    let d = g.decide();
    let ping = Opt::Activate {
        slot: dragon,
        ability: PING,
    };
    (0..d.len()).any(|i| d.candidates.option(Choice::at(i)) == Some(ping))
}

/// The objects the open decision offers.
fn objects<L: Layout>(d: &Decision<L>) -> Vec<L::Slot> {
    let Candidates::Objects(objects) = d.candidates else {
        panic!("no objects offered by {d:?}");
    };
    crate::fixture_slots(objects).collect()
}

/// Activates the ping and returns the objects it may target.
fn activate(g: &mut Game, dragon: Slot) -> Vec<Slot> {
    g.pick(Opt::Activate {
        slot: dragon,
        ability: PING,
    });
    objects(&g.decide())
}

#[test]
fn a_planeswalkers_controller_is_the_defending_player() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let dragon = g.give(g.me, DRAGON.name, Zone::Battlefield);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let walker = g.give(g.them, WALKER.name, Zone::Battlefield);
    let bears = [BEAR.name, OX.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    g.at(g.me, TurnStep::BeginningOfCombat);
    assert!(!offers_ping(&mut g, dragon), "not attacking yet");
    attack(&mut g, dragon, Some(walker));
    let mut offered = activate(&mut g, dragon);
    offered.sort_unstable();
    let mut theirs = bears.to_vec();
    theirs.sort_unstable();
    assert_eq!(offered, theirs);
    g.pick_object(bears[0]);
    g.pass_both();
    assert_eq!(g.s.object(bears[0]).damage(), 1);
    g.at(g.me, TurnStep::EndOfCombat);
    assert!(offers_ping(&mut g, dragon), "still attacking");
}

#[test]
fn the_target_stays_legal_once_the_source_has_died() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let dragon = g.give(g.me, DRAGON.name, Zone::Battlefield);
    let bears = [BEAR.name, OX.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    let removal = g.give(g.me, REMOVAL.name, Zone::Hand);
    attack(&mut g, dragon, None);
    activate(&mut g, dragon);
    g.pick_object(bears[0]);
    g.pick(cast(removal));
    g.pick_object(dragon);
    g.pass_both();
    assert_eq!(g.s.object(dragon).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(g.s.object(bears[0]).damage(), 1);
}

#[test]
fn a_copy_keeps_the_defending_player_once_the_source_has_died() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let dragon = g.give(g.me, DRAGON.name, Zone::Battlefield);
    let bears = [BEAR.name, OX.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    let copier = g.give(g.me, COPIER.name, Zone::Hand);
    let removal = g.give(g.me, REMOVAL.name, Zone::Hand);
    attack(&mut g, dragon, None);
    activate(&mut g, dragon);
    g.pick_object(bears[0]);
    g.pick(cast(copier));
    g.pass_both();
    g.pick(cast(removal));
    g.pick_object(dragon);
    g.pass_both();
    g.pass_both();
    g.pass_both();
    assert_eq!(g.s.object(bears[0]).damage(), 2);
}

#[test]
fn an_attacked_planeswalker_that_has_left_still_names_its_controller() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let dragon = g.give(g.me, DRAGON.name, Zone::Battlefield);
    let walker = g.give(g.them, WALKER.name, Zone::Battlefield);
    let bears = [BEAR.name, OX.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    let removal = g.give(g.me, REMOVAL.name, Zone::Hand);
    attack(&mut g, dragon, Some(walker));
    g.pick(cast(removal));
    g.pick_object(bears[1]);
    g.pass_both();
    g.s.board().place(walker, Zone::Graveyard).unwrap();
    // The Ox is gone, so the Bear is the one target, and it is chosen without asking.
    g.pick(Opt::Activate {
        slot: dragon,
        ability: PING,
    });
    g.pass_both();
    assert_eq!(g.s.object(bears[0]).damage(), 1);
}

#[test]
fn the_target_stays_legal_once_the_source_has_left_combat() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let dragon = g.give(g.me, DRAGON.name, Zone::Battlefield);
    let bears = [BEAR.name, OX.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    attack(&mut g, dragon, None);
    activate(&mut g, dragon);
    g.pick_object(bears[1]);
    let attacker = g.s.permanent_at(dragon).unwrap();
    g.s.remove_from_combat(attacker);
    g.pass_both();
    assert_eq!(g.s.object(bears[1]).damage(), 1);
}

#[test]
fn of_three_players_only_the_attacked_ones_creatures_are_targets() {
    let decks = [DECK; 3];
    let sideboards: [&Decklist; 3] = [&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::BeginningOfCombat);
    let mut put = |owner: Seat, name: &str| {
        let cards =
            s.zone(ZoneKey::Of(owner, Zone::Library)) | s.zone(ZoneKey::Of(owner, Zone::Hand));
        let slot = (crate::fixture_slots(cards))
            .find(|&slot| {
                s.definition_name(&t, slot) == name && s.object(slot).zone() != Zone::Battlefield
            })
            .expect("a card of that name");
        s.board().place(slot, Zone::Battlefield).unwrap();
        s.board().set_sick(slot, false);
        crate::facade::rederive(&mut s, &t).unwrap();
        slot
    };
    let dragon = put(Seat::P0, DRAGON.name);
    put(Seat::P1, BEAR.name);
    let theirs = [BEAR.name, OX.name].map(|name| put(Seat::P2, name));
    let mut x = Scratch::recording();
    let mut activated = false;
    let mut offered = Vec::new();
    while offered.is_empty() {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let option = |wanted: &dyn Fn(Opt<Large>) -> bool| {
            (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c).is_some_and(wanted))
        };
        let choice = match d.kind {
            DecisionKind::Attacker if !s.object(dragon).is_attacking() => {
                option(&|o| o == Opt::attack(dragon))
            }
            DecisionKind::Attacker => option(&|o| o == Opt::Done),
            DecisionKind::AttackTarget => option(&|o| o == Opt::AttackPlayer(Seat::P2)),
            DecisionKind::Priority if !activated && s.object(dragon).is_attacking() => {
                activated = true;
                option(&|o| matches!(o, Opt::Activate { slot, .. } if slot == dragon))
            }
            DecisionKind::Priority => option(&|o| o == Opt::Pass),
            _ => {
                offered = objects(&d);
                break;
            }
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice.expect("offered"));
    }
    offered.sort_unstable();
    let mut theirs = theirs.to_vec();
    theirs.sort_unstable();
    assert_eq!(offered, theirs);
}
