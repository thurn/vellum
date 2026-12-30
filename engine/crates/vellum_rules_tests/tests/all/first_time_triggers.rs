//! "For the first time each turn" (`Limit::FirstTimeEachTurn`): of an event that happens to
//! the ability's own object, as valiant's "Whenever this creature becomes the target of a
//! spell or ability you control for the first time each turn", and of a player's life gain or
//! loss, as Attended Healer's "Whenever you gain life for the first time each turn".
//!
//! Each listener puts a +1/+1 counter on itself, so its counters show how many times it
//! triggered.

use vellum_card::Malformed;
use vellum_card::prelude::*;
use vellum_kernel::format::Format;
use vellum_kernel::listener::Unmatched;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::table::TableError;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, GameTable, Profile};

/// A 1/9 creature card with no mana cost, its keywords and abilities.
macro_rules! creature {
    ($name:expr, $keywords:expr, $abilities:expr $(,)?) => {
        card(
            $name,
            &[Face {
                types: Types::CREATURE,
                power: Some(1),
                toughness: Some(9),
                keywords: $keywords,
                abilities: $abilities,
                ..Face::EMPTY
            }],
        )
    };
}

/// An instant card with no mana cost.
macro_rules! instant {
    ($name:expr, $abilities:expr $(,)?) => {
        card(
            $name,
            &[Face {
                has_mana_cost: true,
                types: Types::INSTANT,
                abilities: $abilities,
                ..Face::EMPTY
            }],
        )
    };
}

static COUNTER: Effect = add_counters(Objects::This, CounterKind::PlusOne, 1);

/// "Valiant — Whenever this creature becomes the target of a spell or ability you control for
/// the first time each turn, put a +1/+1 counter on it."
static VALIANT: CardDef = creature!(
    "Test Valiant",
    Keywords::NONE,
    &[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You))
            .first_time_each_turn()
            .valiant()
            .effect(&COUNTER),
    ],
);
/// The same, with an intervening "if you've gained life this turn".
static VALIANT_IF: CardDef = creature!(
    "Test Valiant If",
    Keywords::NONE,
    &[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You))
            .first_time_each_turn()
            .only_if(&Condition::GainedLifeThisTurn(Players::You))
            .effect(&COUNTER),
    ],
);
/// "Whenever you gain life for the first time each turn, put a +1/+1 counter on this
/// creature."
static HEALER: CardDef = creature!(
    "Test Healer",
    Keywords::NONE,
    &[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
        .first_time_each_turn()
        .effect(&COUNTER)],
);
/// "Whenever an opponent loses life for the first time each turn, put a +1/+1 counter on
/// this creature."
static TAXER: CardDef = creature!(
    "Test Taxer",
    Keywords::NONE,
    &[
        Ability::triggered(&const { Trigger::loses_life(Players::EachOpponent) })
            .first_time_each_turn()
            .effect(&COUNTER),
    ],
);
/// "Whenever you attack with creatures with total power 2 or greater for the first time each turn,
/// put a +1/+1 counter on this creature."
static RAIDER: CardDef = creature!(
    "Test Raider",
    Keywords::NONE,
    &[Ability::triggered(&const { Trigger::attack(Players::You) })
        .triggers_while(&Condition::AttackedWithTotalPower(Players::You, 2))
        .first_time_each_turn()
        .effect(&COUNTER)],
);
/// "Whenever you create one or more tokens for the first time each turn, put a +1/+1 counter on
/// this creature."
static MINTER: CardDef = creature!(
    "Test Minter",
    Keywords::NONE,
    &[
        Ability::triggered(&const { Trigger::creates_tokens(Players::You, Filter::Any) })
            .first_time_each_turn()
            .effect(&COUNTER),
    ],
);
static TOKEN: CardDef = creature!("Test Minted Token", Keywords::NONE, &[]);
/// "Create two tokens."
static MINT: CardDef = instant!(
    "Test Mint",
    &[Ability::spell().effect(&create_tokens(you(), &TOKEN, 2))],
)
.creating(&[&TOKEN]);
/// A creature of power 1 that can attack in each combat of a turn.
static SENTINEL: CardDef = creature!("Test First Sentinel", Keywords::VIGILANCE, &[]);
static LIFELINKER: CardDef = creature!("Test First Lifelinker", Keywords::LIFELINK, &[]);
static BEAR: CardDef = creature!("Test First Bear", Keywords::NONE, &[]);
/// "Target creature gets +1/+0 until end of turn."
static PUMP: CardDef = instant!(
    "Test First Pump",
    &[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
);
/// "Change the target of target spell."
static REDIRECT: CardDef = instant!(
    "Test First Redirect",
    &[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChooseNew,
        }))],
);
/// "Copy target spell. You may choose new targets for the copy."
static FORK: CardDef = instant!(
    "Test First Fork",
    &[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&Effect::CopySpell {
            spells: target(),
            count: Amount::Fixed(1),
            except: None,
            new_targets: true,
            controller: Players::You,
        })],
);
/// "Whenever you cast a spell for the first time each turn": refused, as the game keeps no
/// first time for it. Built without `card`, whose check would refuse it as it compiles.
static REFUSED: CardDef = CardDef {
    name: "Test First Refused",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::triggered(&const { Trigger::casts(Players::You, Filter::Any) })
                .first_time_each_turn()
                .effect(&COUNTER),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &VALIANT,
    &VALIANT_IF,
    &HEALER,
    &TAXER,
    &RAIDER,
    &SENTINEL,
    &LIFELINKER,
    &BEAR,
    &PUMP,
    &REDIRECT,
    &FORK,
    &MINTER,
    &MINT,
    &REFUSED,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (2, VALIANT.name),
    (1, VALIANT_IF.name),
    (1, HEALER.name),
    (1, TAXER.name),
    (1, RAIDER.name),
    (2, SENTINEL.name),
    (2, LIFELINKER.name),
    (2, BEAR.name),
    (4, PUMP.name),
    (1, REDIRECT.name),
    (1, FORK.name),
    (1, MINTER.name),
    (3, MINT.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn counters(g: &Game, slot: Slot) -> u64 {
    u64::from(g.s.counters_of(slot, CounterKind::PlusOne))
}

/// Resolves everything on the stack and every waiting trigger, each question taking its first
/// answer.
fn settle(g: &mut Game) {
    for _ in 0..64 {
        if g.s.stack().is_empty() && g.s.triggers().is_empty() {
            return;
        }
        g.decide();
        g.choose(Choice(0));
    }
    panic!("the stack never emptied");
}

const ME: bool = true;
const THEM: bool = false;

/// Me (`mine`) or my opponent casts a card of theirs from their library at `target`, with priority set to them.
fn cast_at(g: &mut Game, mine: bool, card: &str, target: Slot) -> Slot {
    let player = if mine { g.me } else { g.them };
    let spell = g.give(player, card, crate::facade::state::Zone::Hand);
    g.s.board().set_priority(player);
    g.pick(cast(spell));
    // A spell with one legal target has it chosen without a question.
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        g.pick_object(target);
    }
    spell
}

/// Targets `creature` with a pump spell of `player`'s and resolves it.
fn pump(g: &mut Game, mine: bool, creature: Slot) {
    cast_at(g, mine, PUMP.name, creature);
    settle(g);
}

fn mine(g: &mut Game, name: &str) -> Slot {
    g.give(g.me, name, crate::facade::state::Zone::Battlefield)
}

/// Makes `player` gain or lose `amount` life outside combat, as an effect does.
fn life(g: &mut Game, mine: bool, amount: i16) {
    let player = if mine { g.me } else { g.them };
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    if amount > 0 {
        crate::facade::game::life::gain(&mut game, player, amount).unwrap();
    } else {
        crate::facade::game::life::lose(&mut game, player, -amount).unwrap();
    }
}

/// Begins the next turn, with `active` in their precombat main phase.
fn next_turn(g: &mut Game, mine: bool) {
    let active = if mine { g.me } else { g.them };
    g.s.begin_turn(&g.t).unwrap();
    g.main(active);
}

#[test]
fn targeted_twice_by_your_spells_in_one_turn_triggers_once() {
    let mut g = game();
    let valiant = mine(&mut g, VALIANT.name);
    pump(&mut g, ME, valiant);
    assert_eq!(counters(&g, valiant), 1);
    pump(&mut g, ME, valiant);
    assert_eq!(counters(&g, valiant), 1, "only the first time each turn");
}

#[test]
fn an_opponents_targeting_is_not_the_first_time() {
    let mut g = game();
    let valiant = mine(&mut g, VALIANT.name);
    pump(&mut g, THEM, valiant);
    assert_eq!(counters(&g, valiant), 0, "a spell you don't control");
    g.main(g.me);
    pump(&mut g, ME, valiant);
    assert_eq!(counters(&g, valiant), 1, "then your own spell is the first");
}

#[test]
fn a_spell_retargeted_to_it_is_the_first_time() {
    let mut g = game();
    let valiant = mine(&mut g, VALIANT.name);
    let bear = mine(&mut g, BEAR.name);
    let spell = cast_at(&mut g, ME, PUMP.name, bear);
    assert_eq!(counters(&g, valiant), 0);
    cast_at(&mut g, ME, REDIRECT.name, spell);
    // Redirect resolves and asks for the pump spell's new target.
    for _ in 0..8 {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.choose(Choice(0));
            continue;
        }
        if d.kind == DecisionKind::Target {
            g.pick(crate::facade::Opt::Object(valiant));
            break;
        }
        g.choose(Choice(0));
    }
    settle(&mut g);
    assert_eq!(counters(&g, valiant), 1);
}

#[test]
fn a_copy_targeting_it_is_the_first_time() {
    let mut g = game();
    let valiant = mine(&mut g, VALIANT.name);
    let bear = mine(&mut g, BEAR.name);
    let spell = cast_at(&mut g, ME, PUMP.name, bear);
    cast_at(&mut g, ME, FORK.name, spell);
    // Fork resolves, and the copy's controller chooses a new target for it.
    let mut chose = false;
    for _ in 0..12 {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.choose(Choice(0));
            continue;
        }
        if d.kind == DecisionKind::Target {
            g.pick(crate::facade::Opt::Object(valiant));
            chose = true;
            break;
        }
        // "You may choose new targets": yes.
        g.choose(Choice(0));
    }
    assert!(chose, "the copy's new target was offered");
    settle(&mut g);
    assert_eq!(counters(&g, valiant), 1);
}

#[test]
fn next_turn_it_triggers_again() {
    let mut g = game();
    let valiant = mine(&mut g, VALIANT.name);
    pump(&mut g, ME, valiant);
    next_turn(&mut g, THEM);
    g.main(g.me);
    pump(&mut g, ME, valiant);
    assert_eq!(counters(&g, valiant), 2);
}

#[test]
fn a_permanent_that_leaves_and_returns_is_a_new_object_with_its_own_first_time() {
    let mut g = game();
    let valiant = mine(&mut g, VALIANT.name);
    pump(&mut g, ME, valiant);
    for zone in [
        crate::facade::state::Zone::Graveyard,
        crate::facade::state::Zone::Battlefield,
    ] {
        g.s.move_object(&mut Sink::off(), valiant, zone, Place::Top)
            .unwrap();
    }
    g.s.board().set_sick(valiant, false);
    assert_eq!(counters(&g, valiant), 0);
    pump(&mut g, ME, valiant);
    assert_eq!(counters(&g, valiant), 1);
}

#[test]
fn a_false_intervening_if_still_uses_up_the_first_time() {
    let mut g = game();
    let valiant = mine(&mut g, VALIANT_IF.name);
    pump(&mut g, ME, valiant);
    assert_eq!(counters(&g, valiant), 0, "no life gained yet");
    life(&mut g, ME, 1);
    pump(&mut g, ME, valiant);
    assert_eq!(counters(&g, valiant), 0, "the first time has happened");
}

#[test]
fn life_gained_before_it_entered_was_the_first_time() {
    let mut g = game();
    life(&mut g, ME, 1);
    let healer = mine(&mut g, HEALER.name);
    life(&mut g, ME, 1);
    settle(&mut g);
    assert_eq!(counters(&g, healer), 0);
    next_turn(&mut g, ME);
    life(&mut g, ME, 1);
    settle(&mut g);
    life(&mut g, ME, 1);
    settle(&mut g);
    assert_eq!(counters(&g, healer), 1, "the first gain of the next turn");
}

/// `player` casts and resolves "Create two tokens." The spell each player keeps in hand, which can
/// target the tokens, holds the turn where it is once the stack is empty.
fn mint(g: &mut Game, mine: bool) {
    let player = if mine { g.me } else { g.them };
    let turn = g.s.turn().number();
    g.main(player);
    let spell = g.give(player, MINT.name, crate::facade::state::Zone::Hand);
    g.pick(cast(spell));
    settle(g);
    assert_eq!(g.s.turn().number(), turn, "it is still the same turn");
}

/// A game in which each player holds a spell that can target a creature.
fn minting() -> Game {
    let mut g = game();
    for player in [g.me, g.them] {
        g.give(player, PUMP.name, crate::facade::state::Zone::Hand);
    }
    g
}

#[test]
fn two_tokens_at_once_trigger_it_once_and_later_tokens_do_not() {
    let mut g = minting();
    let minter = mine(&mut g, MINTER.name);
    mint(&mut g, ME);
    assert_eq!(counters(&g, minter), 1);
    mint(&mut g, ME);
    assert_eq!(counters(&g, minter), 1, "a second creation in the turn");
    next_turn(&mut g, THEM);
    mint(&mut g, THEM);
    assert_eq!(counters(&g, minter), 1, "an opponent creates them");
}

#[test]
fn tokens_created_before_it_entered_were_the_first_time() {
    let mut g = minting();
    mint(&mut g, ME);
    let minter = mine(&mut g, MINTER.name);
    mint(&mut g, ME);
    assert_eq!(counters(&g, minter), 0);
    next_turn(&mut g, ME);
    mint(&mut g, ME);
    assert_eq!(
        counters(&g, minter),
        1,
        "the first creation of the next turn"
    );
}

#[test]
fn two_lifelink_attackers_at_once_trigger_it_once() {
    let mut g = game();
    let healer = mine(&mut g, HEALER.name);
    let first = mine(&mut g, LIFELINKER.name);
    let second = mine(&mut g, LIFELINKER.name);
    attack(&mut g, &[first, second]);
    assert_eq!(g.s.player(g.me).life(), 22);
    assert_eq!(counters(&g, healer), 1);
}

#[test]
fn the_first_life_loss_of_the_turn_to_combat_damage_triggers_it_once() {
    let mut g = game();
    let taxer = mine(&mut g, TAXER.name);
    let first = mine(&mut g, BEAR.name);
    let second = mine(&mut g, BEAR.name);
    attack(&mut g, &[first, second]);
    assert_eq!(g.s.player(g.them).life(), 18);
    assert_eq!(counters(&g, taxer), 1);
    life(&mut g, THEM, -1);
    settle(&mut g);
    assert_eq!(counters(&g, taxer), 1, "a later loss is not the first");
}

#[test]
fn a_first_time_trigger_the_game_keeps_no_first_time_for_is_refused() {
    let deck: &Decklist = &[(1, REFUSED.name), (39, LAND.name)];
    assert_eq!(
        GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).map(|_| ()),
        Err(TableError::Trigger {
            card: REFUSED.name,
            unmatched: Unmatched::FirstTime,
        })
    );
    assert_eq!(REFUSED.check(), Err(Malformed::FirstTime));
    assert_eq!(VALIANT.check(), Ok(()));
    assert_eq!(TAXER.check(), Ok(()));
}

/// The active player attacks with `attackers`, unblocked, and every trigger resolves, until
/// combat ends.
fn attack(g: &mut Game, attackers: &[Slot]) {
    let mut attacking = attackers.iter();
    // A land to play keeps the game from passing through the rest of the turn unasked.
    g.give(g.me, LAND.name, crate::facade::state::Zone::Hand);
    let turn = g.s.turn().number();
    for _ in 0..64 {
        assert_eq!(g.s.turn().number(), turn, "combat ended within the turn");
        if matches!(
            g.s.turn().step(),
            TurnStep::EndOfCombat | TurnStep::PostcombatMain
        ) && g.s.stack().is_empty()
            && g.s.triggers().is_empty()
        {
            return;
        }
        let d = g.decide();
        match d.kind {
            // Offered by name: the card given may be offered as another slot of its name.
            DecisionKind::Attacker => match attacking.next() {
                Some(&wanted) => {
                    let name = g.s.definition_name(&g.t, wanted);
                    let c = (0..d.len() as u16)
                        .map(Choice)
                        .find(|&c| match d.candidates.option(c) {
                            Some(crate::facade::Opt::Attack { slot, .. }) => {
                                g.s.definition_name(&g.t, slot) == name
                            }
                            _ => false,
                        })
                        .unwrap_or_else(|| panic!("{name} not offered in {d:?}"));
                    g.choose(c);
                }
                None => g.pick(crate::facade::Opt::Done),
            },
            DecisionKind::Blocker => g.pick(crate::facade::Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
    panic!("combat never ended");
}

/// Attacks as [`attack`] does, ends the combat, and returns to a main phase of the same turn, from
/// which another combat follows.
fn attack_and_return(g: &mut Game, attackers: &[Slot]) {
    attack(g, attackers);
    while g.s.turn().step() == TurnStep::EndOfCombat {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.turn().step(), TurnStep::PostcombatMain);
    g.main(g.me);
}

#[test]
fn an_attack_with_enough_power_triggers_it_the_first_time_each_turn() {
    let mut g = game();
    g.main(g.me);
    let raider = mine(&mut g, RAIDER.name);
    let first = mine(&mut g, SENTINEL.name);
    let second = mine(&mut g, SENTINEL.name);
    attack_and_return(&mut g, &[first]);
    assert_eq!(counters(&g, raider), 0, "too little power");
    attack_and_return(&mut g, &[first, second]);
    assert_eq!(
        counters(&g, raider),
        1,
        "the smaller attack was not the first"
    );
    attack_and_return(&mut g, &[first, second]);
    assert_eq!(counters(&g, raider), 1, "only the first time each turn");
    next_turn(&mut g, ME);
    attack_and_return(&mut g, &[first, second]);
    assert_eq!(counters(&g, raider), 2, "the first time in another turn");
}

/// Attended Healer's ruling says the same of a player's first life gain.
#[test]
fn an_attack_before_it_arrived_was_the_first_time() {
    let mut g = game();
    g.main(g.me);
    let first = mine(&mut g, SENTINEL.name);
    let second = mine(&mut g, SENTINEL.name);
    attack_and_return(&mut g, &[first, second]);
    let raider = mine(&mut g, RAIDER.name);
    attack_and_return(&mut g, &[first, second]);
    assert_eq!(counters(&g, raider), 0);
}
