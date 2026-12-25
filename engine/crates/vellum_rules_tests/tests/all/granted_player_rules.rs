//! "Equipped creature has 'You can't lose the game and your opponents can't win the game.'": a rule
//! about players that another object grants to a permanent ([CR 109.5]): "The words “you” and
//! “your” on an object refer to the object’s controller".
//!
//! [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095

use vellum_card::prelude::{
    Ability, CardDef, Face, Filter, Governed, LayerSpec, Modification, Objects, PlayerRules,
    Players, RuleChange, Types, When, Zone as CardZone, card,
};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Profile};

const fn rule(players: Players, what: PlayerRules) -> RuleChange {
    RuleChange {
        players,
        what: Governed::Player(what),
        when: When::AsUsual,
    }
}

static HALO: CardDef = card(
    "Test Halo",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0), Modification::grant(1)],
        })])
        .grants(&[
            Ability::rule_change(&rule(Players::You, PlayerRules::CANT_LOSE_GAME)),
            Ability::rule_change(&rule(Players::EachOpponent, PlayerRules::CANT_WIN_GAME)),
        ])],
);

/// "Creatures lose all abilities."
static HUSH: CardDef = card(
    "Test Hush",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: CardZone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &HALO, &HUSH]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (8, "Test Bear"),
    (2, "Test Halo"),
    (2, "Test Hush"),
];

/// The first player's halo and creature, and the second player's creature.
fn game() -> (Game, Slot, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let halo = g.give(me, "Test Halo", Zone::Battlefield);
    let mine = g.give(me, "Test Bear", Zone::Battlefield);
    let theirs = g.give(them, "Test Bear", Zone::Battlefield);
    (g, halo, mine, theirs)
}

/// The changes in force for `player`.
fn changes(g: &mut Game, player: Seat) -> PlayerRules {
    vellum_rules::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    (g.s.rules_for(player).iter()).fold(PlayerRules::default(), |all, id| {
        if let Governed::Player(changes) = g.t.rule(id).what {
            all.union(changes)
        } else {
            all
        }
    })
}

#[test]
fn a_player_at_no_life_plays_on_while_their_creature_is_equipped() {
    let (mut g, halo, mine, _) = game();
    let (me, them) = (g.me, g.them);
    g.s.board().attach(halo, mine);
    assert_eq!(changes(&mut g, me), PlayerRules::CANT_LOSE_GAME);
    assert_eq!(changes(&mut g, them), PlayerRules::CANT_WIN_GAME);
    g.s.board().set_life(me, 0);
    g.decide();
    assert_eq!(g.s.outcome(), None);

    // The rule ends as the Equipment leaves, and the player then loses.
    g.s.move_object(&mut Sink::off(), halo, Zone::Graveyard, Place::Top)
        .unwrap();
    assert_eq!(changes(&mut g, me), PlayerRules::default());
    assert_eq!(changes(&mut g, them), PlayerRules::default());
}

/// "You" is the controller of the creature with the ability, not of the Equipment.
#[test]
fn an_opponents_equipped_creature_protects_the_opponent() {
    let (mut g, halo, _, theirs) = game();
    let (me, them) = (g.me, g.them);
    g.s.board().attach(halo, theirs);
    assert_eq!(changes(&mut g, them), PlayerRules::CANT_LOSE_GAME);
    assert_eq!(changes(&mut g, me), PlayerRules::CANT_WIN_GAME);
}

/// An unattached Equipment grants nothing, and neither does one whose creature then loses all
/// abilities (see CR 613.7).
#[test]
fn a_creature_without_the_ability_changes_no_rule() {
    let (mut g, halo, mine, _) = game();
    let me = g.me;
    assert_eq!(changes(&mut g, me), PlayerRules::default());
    g.s.board().attach(halo, mine);
    g.give(me, "Test Hush", Zone::Battlefield);
    assert_eq!(changes(&mut g, me), PlayerRules::default());
}
