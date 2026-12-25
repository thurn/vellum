//! "Whenever an instant or sorcery spell you control that targets only a single creature deals
//! damage to that creature" ([`DealtTo::SoleTarget`]): the number of targets is that of the
//! different objects chosen as the spell was cast (see CR 115.9c), whatever became of them since.
//!
//! The listener gains 10 life for each time it triggers and then "that much" life, so a life
//! total shows both how often it triggered and for how much. The oracles both forget a target that
//! has become illegal, so the rules library has no scenario of that.

use vellum_card::effect::build::{creature, gain_life, sequence, you, yours};
use vellum_card::{Dealing, DealtTo, SpecIx, TargetSpec};

use super::LAND;
use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::card::{
    Ability, Amount, CardDef, Effect, Face, Players, Recipients, Subject, Trigger, Types,
};
use crate::facade::filter::Filter;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile, Slot};

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(5),
    ..Face::EMPTY
};
const INSTANT: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    ..Face::EMPTY
};
static LISTENER: CardDef = vellum_card::definition::card(
    "Test Listener",
    &[Face {
        abilities: &[Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                yours(),
            ])),
            Dealing::Any,
            DealtTo::SoleTarget(&creature()),
        ))
        .effect(&sequence(&[
            gain_life(you(), 10),
            Effect::GainLife {
                player: Players::You,
                amount: Amount::Carried,
            },
        ]))],
        ..CREATURE
    }],
);
const fn one_damage(spec: u8) -> Effect {
    Effect::DealDamage {
        to: Recipients::Permanents(vellum_card::Objects::Target(SpecIx::new(spec))),
        amount: Amount::Fixed(1),
    }
}
/// "Deals 1 damage to each of one or two target creatures."
static SPARKS: CardDef = vellum_card::definition::card(
    "Test Sparks",
    &[Face {
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature().range(1, 2))
            .effect(&one_damage(0))],
        ..INSTANT
    }],
);
/// "Deals 1 damage to target creature. Then deals 1 damage to target creature."
static TWICE: CardDef = vellum_card::definition::card(
    "Test Twice",
    &[Face {
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
            .effect(&sequence(&[one_damage(0), one_damage(1)]))],
        ..INSTANT
    }],
);
static FIRST: CardDef = vellum_card::definition::card("Test First", &[CREATURE]);
static SECOND: CardDef = vellum_card::definition::card("Test Second", &[CREATURE]);

static CARDS: CardTable = CardTable::new(&[&LAND, &LISTENER, &SPARKS, &TWICE, &FIRST, &SECOND]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, LISTENER.name),
    (2, SPARKS.name),
    (2, TWICE.name),
    (2, FIRST.name),
    (2, SECOND.name),
];

struct Board {
    game: Game,
    spell: Slot,
    first: Slot,
    second: Slot,
}

/// A listener of the starting player's, `spell` in their hand and two creatures of the other's.
fn board(spell: &str) -> Board {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.give(game.me, LISTENER.name, Zone::Battlefield);
    let first = game.give(game.them, FIRST.name, Zone::Battlefield);
    let second = game.give(game.them, SECOND.name, Zone::Battlefield);
    let spell = game.give(game.me, spell, Zone::Hand);
    Board {
        game,
        spell,
        first,
        second,
    }
}

impl Board {
    /// Resolves the stack and returns the life the listener's controller has then.
    fn life(mut self) -> i64 {
        resolve_all(&self.game.t, &mut self.game.s, &mut self.game.x);
        i64::from(self.game.s.player(self.game.me).life())
    }
}

#[test]
fn a_spell_with_one_target_is_heard() {
    let mut b = board(SPARKS.name);
    b.game.pick(cast(b.spell));
    b.game.pick(Opt::Number(1));
    b.game.pick_object(b.first);
    assert_eq!(b.life(), 20 + 10 + 1);
}

#[test]
fn a_spell_with_two_targets_is_not_heard() {
    let mut b = board(SPARKS.name);
    b.game.pick(cast(b.spell));
    b.game.pick(Opt::Number(2));
    b.game.pick_object(b.first);
    b.game.pick_object(b.second);
    assert_eq!(b.life(), 20);
}

#[test]
fn a_target_that_left_before_the_spell_resolves_still_counts() {
    let mut b = board(SPARKS.name);
    b.game.pick(cast(b.spell));
    b.game.pick(Opt::Number(2));
    b.game.pick_object(b.first);
    b.game.pick_object(b.second);
    b.game
        .s
        .move_object(&mut Sink::off(), b.first, Zone::Graveyard, Place::Top)
        .unwrap();
    let second = b.second;
    resolve_all(&b.game.t, &mut b.game.s, &mut b.game.x);
    assert_eq!(b.game.s.object(second).damage(), 1);
    assert_eq!(b.life(), 20);
}

#[test]
fn two_targets_that_are_one_creature_count_as_one() {
    let mut b = board(TWICE.name);
    b.game.pick(cast(b.spell));
    b.game.pick_object(b.first);
    b.game.pick_object(b.first);
    // Two events of 1 damage each.
    assert_eq!(b.life(), 20 + 2 * (10 + 1));
}
