//! What other cards say of boast abilities: creatures that can boast twice in a turn
//! ([`PermanentRule::BoastTwice`]), boast abilities that cost less ([`CostedAbilities::Boast`]) and
//! abilities that trigger on one being activated ([`vellum_card::Act::ActivatesBoast`]).

use vellum_card::prelude::*;
use vellum_card::{CounterKind, PermanentRule};

use super::LAND;
use super::cast::{Game, index_of};
use super::events::with_game;
use crate::facade::card::ObjectAbility;
use crate::facade::continuous;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Duration;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

/// "Boast — {2}: You gain 1 life." and "{0}: You gain 1 life. Activate only once each turn."
static BOASTER: CardDef = card(
    "Test Boaster",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 2)
        .abilities(&[
            Ability::activated(Cost::mana(mana("{2}")))
                .effect(&gain_life(you(), 1))
                .boast(),
            Ability::activated(Cost::NONE)
                .effect(&gain_life(you(), 1))
                .once_each_turn(),
        ])],
);

/// "Creatures you control can boast twice during each of your turns rather than once."
static TELLER: CardDef = card(
    "Test Teller",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: permanents(creature_you_control()),
                rule: PermanentRule::BoastTwice,
            },
            when: When::AsUsual,
        })])],
);

/// "Boast abilities you activate cost {1} less to activate for each enchantment you control."
static HAGGLER: CardDef = card(
    "Test Haggler",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::ability_costs_less_by(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 0,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Boast,
                targeting: None,
            },
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                yours(),
            ]))),
        ))])],
);

/// "{2}: You gain 1 life.", which is no boast ability.
static FOUNT: CardDef = card(
    "Test Fount",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::mana(mana("{2}"))).effect(&gain_life(you(), 1))])],
);

/// "Whenever you activate a boast ability, put a +1/+1 counter on this creature."
static RAIDER: CardDef =
    card(
        "Test Raider",
        &[Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .abilities(
                &[Ability::triggered(&Trigger::activates_boast(Players::You))
                    .effect(&add_counters(this(), CounterKind::PlusOne, 1))],
            )],
    );

/// "Whenever you activate an ability that isn't a mana ability, put a +1/+1 counter on this
/// creature."
static WITNESS: CardDef = card(
    "Test Witness",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::triggered(&Trigger::activates(Players::You))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BOASTER, &TELLER, &HAGGLER, &FOUNT, &RAIDER, &WITNESS,
]);
const DECK: &[(u8, &str)] = &[
    (20, LAND.name),
    (4, BOASTER.name),
    (4, TELLER.name),
    (2, HAGGLER.name),
    (2, FOUNT.name),
    (2, RAIDER.name),
    (2, WITNESS.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn lands(g: &mut Game, player: Seat, n: usize) {
    for _ in 0..n {
        g.give(player, LAND.name, Zone::Battlefield);
    }
}

fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, opt).is_some()
}

fn use_it(g: &mut Game, slot: Slot) {
    g.pick(activate(slot));
    resolve(g);
}

/// Passes until the stack is empty, putting triggers on it in the order they are listed.
fn resolve(g: &mut Game) {
    loop {
        let d = g.current();
        if d.kind == DecisionKind::TriggerOrder {
            g.choose(Choice(0));
        } else if g.s.stack().is_empty() {
            break;
        } else {
            g.pass_both();
        }
    }
}

fn counters(g: &Game, slot: Slot) -> i64 {
    use vellum_kernel::Number as _;
    g.s.counters_of(slot, CounterKind::PlusOne).to_i64()
}

fn refresh(g: &mut Game) {
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

/// Declares `attacker` the only attacker and plays on to the end of my turn.
fn attack_to_the_end(g: &mut Game, attacker: Slot) {
    g.at(g.me, TurnStep::BeginningOfCombat);
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Attacker => {
                // Once it is declared, the other creatures that could attack are still offered.
                let attack = index_of(&d, Opt::attack(attacker));
                g.choose(attack.or_else(|| index_of(&d, Opt::Done)).unwrap());
            }
            DecisionKind::Priority
                if g.s.turn().step() == TurnStep::End && g.s.stack().is_empty() =>
            {
                break;
            }
            _ => g.choose(Choice(0)),
        }
    }
}

#[test]
fn a_creature_boasts_twice_but_not_three_times() {
    let mut g = game();
    let owner = g.me;
    lands(&mut g, owner, 6);
    let boaster = g.give(g.me, BOASTER.name, Zone::Battlefield);
    // Two of them still allow two.
    g.give(g.me, TELLER.name, Zone::Battlefield);
    g.give(g.me, TELLER.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(!offers(&mut g, activate(boaster)), "it has not attacked");
    attack_to_the_end(&mut g, boaster);
    // The second may be activated while the first is on the stack.
    g.pick(activate(boaster));
    assert!(offers(&mut g, activate(boaster)));
    g.pick(activate(boaster));
    assert!(!offers(&mut g, activate(boaster)), "not a third time");
    resolve(&mut g);
    assert_eq!(g.s.player(g.me).life(), 22);
    assert!(!offers(&mut g, activate(boaster)));
}

#[test]
fn another_once_each_turn_ability_of_the_creature_still_works_once() {
    let mut g = game();
    let boaster = g.give(g.me, BOASTER.name, Zone::Battlefield);
    g.give(g.me, TELLER.name, Zone::Battlefield);
    refresh(&mut g);
    let once = Opt::Activate {
        slot: boaster,
        ability: ObjectAbility::own(1),
    };
    g.pick(once);
    resolve(&mut g);
    assert!(!offers(&mut g, once));
}

#[test]
fn an_effect_that_arrives_after_the_first_boast_allows_the_second() {
    let mut g = game();
    let owner = g.me;
    lands(&mut g, owner, 4);
    let boaster = g.give(g.me, BOASTER.name, Zone::Battlefield);
    attack_to_the_end(&mut g, boaster);
    use_it(&mut g, boaster);
    assert!(!offers(&mut g, activate(boaster)));
    // An opponent's says it of the opponent's creatures.
    g.give(g.them, TELLER.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(!offers(&mut g, activate(boaster)));
    g.give(g.me, TELLER.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(offers(&mut g, activate(boaster)));
}

/// "During each of your turns": a player who gains control of the creature in the turn it attacked
/// in, which is not theirs, may boast with it only once.
#[test]
fn a_second_boast_is_for_the_players_own_turn() {
    let mut g = game();
    let owner = g.them;
    lands(&mut g, owner, 6);
    let boaster = g.give(g.me, BOASTER.name, Zone::Battlefield);
    let thief = g.give(g.them, BOASTER.name, Zone::Battlefield);
    g.give(g.them, TELLER.name, Zone::Battlefield);
    refresh(&mut g);
    attack_to_the_end(&mut g, boaster);
    let stolen = g.s.object_ref(boaster);
    with_game(&g.t, &mut g.s, &mut g.x, thief, |game, resolution| {
        let stolen = game.state().permanent(stolen).unwrap();
        continuous::gain_control(game, resolution, stolen, Duration::EndOfTurn).unwrap();
    });
    refresh(&mut g);
    g.s.board().set_priority(g.them);
    g.pick(activate(boaster));
    g.s.board().set_priority(g.them);
    assert!(!offers(&mut g, activate(boaster)));
}

/// Two enchantments take {2} off the boast ability, and nothing off an ability that isn't one or
/// off the opponent's boast.
#[test]
fn boast_abilities_alone_cost_less() {
    let mut g = game();
    let boaster = g.give(g.me, BOASTER.name, Zone::Battlefield);
    let fount = g.give(g.me, FOUNT.name, Zone::Battlefield);
    g.give(g.me, HAGGLER.name, Zone::Battlefield);
    attack_to_the_end(&mut g, boaster);
    assert!(!offers(&mut g, activate(boaster)), "it still costs {{1}}");
    g.give(g.me, TELLER.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(offers(&mut g, activate(boaster)));
    assert!(!offers(&mut g, activate(fount)));
    use_it(&mut g, boaster);
    assert_eq!(g.s.player(g.me).life(), 21);
}

/// The trigger goes on the stack above the boast ability and resolves first. A trigger on
/// activating any ability hears a boast ability too, and one on boasting hears no other ability.
#[test]
fn activating_a_boast_ability_triggers_what_watches_for_it() {
    let mut g = game();
    let owner = g.me;
    lands(&mut g, owner, 4);
    let boaster = g.give(g.me, BOASTER.name, Zone::Battlefield);
    let fount = g.give(g.me, FOUNT.name, Zone::Battlefield);
    let raider = g.give(g.me, RAIDER.name, Zone::Battlefield);
    let witness = g.give(g.me, WITNESS.name, Zone::Battlefield);
    let theirs = g.give(g.them, RAIDER.name, Zone::Battlefield);
    attack_to_the_end(&mut g, boaster);
    use_it(&mut g, fount);
    assert_eq!(
        [raider, witness, theirs].map(|slot| counters(&g, slot)),
        [0, 1, 0]
    );
    let life = g.s.player(g.me).life();
    use_it(&mut g, boaster);
    assert_eq!(
        [raider, witness, theirs].map(|slot| counters(&g, slot)),
        [1, 2, 0]
    );
    assert_eq!(g.s.player(g.me).life(), life + 1);
}
