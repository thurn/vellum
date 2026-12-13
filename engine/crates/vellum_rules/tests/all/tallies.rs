//! The turn counts the table keeps at places only for a game whose cards read them: the life
//! each player gained (CR 119.9: gaining 0 life is no life gain event), the creatures each
//! player controlled that died (CR 700.4), the permanent cards put into each player's
//! graveyard (CR 700.11, "descended") and the crimes each player committed (CR 700.13). No
//! vocabulary entry reads them yet, so each test asks the table for their places
//! ([`GameTable::read_tallies`]) and reads them with `State::counted`.

use vellum_card::effect::build::{
    create_tokens, deal_damage_to_any_target, gain_life, lose_life, modify, target, you,
};
use vellum_card::{Duration, Modification, Span, TargetSpec};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Entry, Reason};
use crate::facade::state::{Count, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, Profile};

/// A sorcery with no mana cost that does `effect`.
macro_rules! sorcery {
    ($name:literal, $effect:expr) => {
        CardDef {
            name: $name,
            shape: vellum_card::definition::Shape::Single,
            tokens: &[],
            faces: &[Face {
                types: Types::SORCERY,
                abilities: &[Ability::spell().effect(&$effect)],
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        }
    };
}

static SALVE: CardDef = sorcery!("Test Salve", gain_life(you(), 2));
static MEND: CardDef = sorcery!("Test Mend", gain_life(you(), 1));
static NOTHING: CardDef = sorcery!("Test Nothing", gain_life(you(), 0));
static BLEED: CardDef = sorcery!("Test Bleed", lose_life(you(), 5));

static SPIRIT: CardDef = CardDef {
    name: "Test Spirit Token",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Create a 1/1 Spirit creature token."
static SUMMON: CardDef = CardDef {
    tokens: &[&SPIRIT],
    ..sorcery!("Test Summon", create_tokens(you(), &SPIRIT, 1))
};

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Test Bolt deals 3 damage to any target", for no mana.
static BOLT: CardDef = CardDef {
    name: "Test Bolt",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::any_target()])
            .effect(&deal_damage_to_any_target(3))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Gain control of target permanent", for no mana.
static STEAL: CardDef = CardDef {
    name: "Test Steal",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::permanent(Filter::Any)])
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SALVE, &MEND, &NOTHING, &BLEED, &SUMMON, &BEAR, &BOLT, &STEAL,
]);

const DECK: &Decklist = &[
    (12, "Test Land"),
    (4, "Test Salve"),
    (4, "Test Mend"),
    (2, "Test Nothing"),
    (2, "Test Bleed"),
    (4, "Test Summon"),
    (6, "Test Bear"),
    (4, "Test Bolt"),
    (2, "Test Steal"),
];

/// The four new counts of this turn, and life gained of last turn: five places, as many as
/// `Small` keeps.
const READS: [(Count, Span); 5] = [
    (Count::LifeGained, Span::ThisTurn),
    (Count::CreaturesDied, Span::ThisTurn),
    (Count::Descended, Span::ThisTurn),
    (Count::Crimes, Span::ThisTurn),
    (Count::LifeGained, Span::LastTurn),
];

/// A game whose table keeps the counts of [`READS`], though none of its cards reads them.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let t: &mut GameTable = &mut g.t;
    t.read_tallies(&READS);
    g
}

fn tally(g: &Game, count: Count, player: Seat) -> u8 {
    g.s.counted(&g.t, count, Span::ThisTurn, player)
}

/// Casts the card named `name` from `player`'s library, aimed at `target` if it has one, and
/// lets it resolve. The only legal target is chosen with no decision.
fn cast_from_library(g: &mut Game, player: Seat, name: &str, target: Option<Opt>) -> Slot {
    let slot = g.give(player, name, Zone::Hand);
    g.pick(cast(slot));
    if let Some(target) = target
        && g.current().kind == DecisionKind::Target
    {
        match target {
            Opt::Object(slot) if g.decide().candidates.option(Choice(0)).is_none() => {
                g.pick_object(slot);
            }
            target => g.pick(target),
        }
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    // The state-based actions a resolution leaves to do happen before the next decision.
    g.current();
    slot
}

/// Puts the object in `slot` into its owner's graveyard, for `reason`.
fn to_graveyard(g: &mut Game, slot: Slot, reason: Reason) {
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        Bitboard::single(slot),
        Zone::Graveyard,
        reason,
        Entry::default(),
    )
    .unwrap();
}

#[test]
fn the_new_counts_are_kept_only_where_the_table_gives_them_a_place() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    cast_from_library(&mut g, me, "Test Salve", None);
    for (count, _) in READS {
        assert_eq!(g.t.tally_place(count, Span::ThisTurn), None);
        assert_eq!(tally(&g, count, me), 0);
    }
}

#[test]
fn life_gained_is_the_total_gained_whatever_was_lost_and_gaining_zero_adds_nothing() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    cast_from_library(&mut g, me, "Test Salve", None);
    cast_from_library(&mut g, me, "Test Bleed", None);
    cast_from_library(&mut g, me, "Test Mend", None);
    assert_eq!(tally(&g, Count::LifeGained, me), 3);
    cast_from_library(&mut g, me, "Test Nothing", None);
    assert_eq!(tally(&g, Count::LifeGained, me), 3);
    assert_eq!(tally(&g, Count::LifeGained, them), 0);
    // Life lost is kept only where a card reads it.
    assert_eq!(tally(&g, Count::LifeLost, me), 0);

    // The next turn, whoever's it is, begins with none gained, and keeps this one's as last
    // turn's; the turn after that forgets it.
    g.s.begin_turn(&g.t).unwrap();
    assert_eq!(tally(&g, Count::LifeGained, me), 0);
    assert_eq!(g.s.counted(&g.t, Count::LifeGained, Span::LastTurn, me), 3);
    g.s.begin_turn(&g.t).unwrap();
    assert_eq!(g.s.counted(&g.t, Count::LifeGained, Span::LastTurn, me), 0);
}

#[test]
fn a_token_creature_dying_counts_as_a_death_and_not_as_descending() {
    let mut g = game();
    let me = g.me;
    cast_from_library(&mut g, me, "Test Summon", None);
    let token = *(g.s.battlefield().iter())
        .find(|&&slot| g.s.object(slot).is_token())
        .expect("the Spirit token");
    to_graveyard(&mut g, token, Reason::Destroy);
    assert_eq!(tally(&g, Count::CreaturesDied, me), 1);
    assert_eq!(tally(&g, Count::Descended, me), 0);
}

#[test]
fn a_permanent_card_put_into_a_graveyard_from_anywhere_is_a_descent() {
    let mut g = game();
    let me = g.me;
    // Milled: a creature card and a land card are permanent cards; a sorcery card is not.
    for (name, descended) in [("Test Bear", 1), ("Test Land", 2), ("Test Salve", 2)] {
        let slot = g.give(me, name, Zone::Library);
        to_graveyard(&mut g, slot, Reason::Mill);
        assert_eq!(tally(&g, Count::Descended, me), descended, "{name}");
    }
    // Dying from the battlefield: a death and a descent.
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    to_graveyard(&mut g, bear, Reason::Destroy);
    assert_eq!(tally(&g, Count::Descended, me), 3);
    assert_eq!(tally(&g, Count::CreaturesDied, me), 1);
    assert_eq!(tally(&g, Count::Descended, g.them), 0);
}

#[test]
fn a_stolen_creature_dies_for_its_controller_and_descends_for_its_owner() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(them, "Test Bear", Zone::Battlefield);
    cast_from_library(&mut g, me, "Test Steal", Some(Opt::Object(bear)));
    assert_eq!(g.s.controller(bear), me);
    // Stealing their permanent was a crime.
    assert_eq!(tally(&g, Count::Crimes, me), 1);
    to_graveyard(&mut g, bear, Reason::Destroy);
    assert_eq!(tally(&g, Count::CreaturesDied, me), 1);
    assert_eq!(tally(&g, Count::CreaturesDied, them), 0);
    assert_eq!(tally(&g, Count::Descended, them), 1);
    assert_eq!(tally(&g, Count::Descended, me), 0);
}

#[test]
fn a_spell_that_targets_an_opponent_is_a_crime() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    cast_from_library(&mut g, me, "Test Bolt", Some(Opt::Player(them)));
    assert_eq!(tally(&g, Count::Crimes, me), 1);
    cast_from_library(&mut g, me, "Test Bolt", Some(Opt::Player(me)));
    assert_eq!(tally(&g, Count::Crimes, me), 1);
    assert_eq!(tally(&g, Count::Crimes, them), 0);
}
