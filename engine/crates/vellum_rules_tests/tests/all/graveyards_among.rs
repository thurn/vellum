//! The permission to play a land and cast a spell from among some cards of every graveyard in each of
//! your turns ([`Ability::play_from_graveyards_each_turn_among`]), and the one to do either from your
//! own graveyard ([`Ability::play_one_from_graveyard_each_turn_among`]).

use vellum_card::EachTurnAmong;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Keywords, ManaCost, Types};
use crate::facade::casting::castable_from_graveyard;
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

static FROM_LIBRARIES: EachTurnAmong = EachTurnAmong {
    spells: Filter::Any,
    cards: Filter::PutIntoGraveyardThisTurn {
        from: Some(Zone::Library),
    },
};

/// "During each of your turns, you may play a land and cast a spell from among cards in graveyards that
/// were put there from libraries this turn."
static DIGGER: CardDef = vellum_card::card(
    "Test Digger",
    &[Face::EMPTY
        .cost(ManaCost::generic(6))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::play_from_graveyards_each_turn_among(
            &FROM_LIBRARIES,
        )])],
);

/// A creature for {0} with flash, so that only the permission can stop its cast.
static BEAST: CardDef = vellum_card::card(
    "Test Beast",
    &[Face {
        cost: ManaCost::generic(0),
        types: Types::CREATURE,
        keywords: Keywords::FLASH,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Once during each of your turns, you may play a land or cast a permanent spell from among cards in
/// your graveyard that were put there from your library this turn."
static SCAVENGER: CardDef = vellum_card::card(
    "Test Scavenger",
    &[Face::EMPTY
        .cost(ManaCost::generic(6))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::play_one_from_graveyard_each_turn_among(
            &FROM_LIBRARIES,
        )])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &DIGGER, &SCAVENGER, &BEAST]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (4, DIGGER.name),
    (4, SCAVENGER.name),
    (8, BEAST.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.main(g.me);
    g
}

/// Puts a card of `player`'s into their graveyard as one from `from` this turn.
fn buried(g: &mut Game, player: Seat, name: &str, from: Zone) -> Slot {
    let slot = g.give(player, name, Zone::Graveyard);
    // The move noted where it really came from, which is the library.
    if from != Zone::Library {
        let hand = Zone::Hand;
        g.s.move_object(&mut g.x.events, slot, hand, Place::Top)
            .unwrap();
        g.s.move_object(&mut g.x.events, slot, Zone::Graveyard, Place::Top)
            .unwrap();
    }
    if !g.s.put_into_graveyard_this_turn(slot, None) {
        g.s.remember_put_into_graveyard(slot, from).unwrap();
    }
    slot
}

fn plays_land(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    (0..d.len()).any(|i| {
        d.candidates.option(Choice(u16::try_from(i).unwrap())) == Some(Opt::PlayLand(slot))
    })
}

#[test]
fn the_land_and_the_spell_are_used_apart_and_come_from_any_graveyard() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, DIGGER.name, Zone::Battlefield);
    let land = buried(&mut g, them, LAND.name, Zone::Library);
    let first = buried(&mut g, them, BEAST.name, Zone::Library);
    let second = buried(&mut g, me, BEAST.name, Zone::Library);
    g.current();
    let shown = castable_from_graveyard(&g.s, &g.t, me);
    assert!(shown.contains(land) && shown.contains(first) && shown.contains(second));

    g.pick(cast(first));
    g.pass_both();
    assert_eq!(g.s.object(first).zone(), Zone::Battlefield);
    assert_eq!(g.s.controller(first), me);
    assert!(!g.offers_cast(second), "one spell a turn");

    assert!(plays_land(&mut g, land), "the land has a use of its own");
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.controller(land), me);
}

#[test]
fn a_land_played_first_leaves_the_spell() {
    let mut g = game();
    let me = g.me;
    g.give(me, DIGGER.name, Zone::Battlefield);
    let land = buried(&mut g, me, LAND.name, Zone::Library);
    let beast = buried(&mut g, me, BEAST.name, Zone::Library);
    g.pick(Opt::PlayLand(land));
    assert!(g.offers_cast(beast));
}

#[test]
fn a_card_from_a_hand_is_out_of_reach() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, DIGGER.name, Zone::Battlefield);
    for player in [me, them] {
        let beast = buried(&mut g, player, BEAST.name, Zone::Hand);
        let land = buried(&mut g, player, LAND.name, Zone::Hand);
        assert!(!g.offers_cast(beast));
        assert!(!plays_land(&mut g, land));
        assert!(castable_from_graveyard(&g.s, &g.t, me).is_empty());
    }
}

#[test]
fn a_second_permanent_gives_a_second_spell_and_no_second_land_play() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, DIGGER.name, Zone::Battlefield);
    let first = buried(&mut g, them, BEAST.name, Zone::Library);
    let land = buried(&mut g, them, LAND.name, Zone::Library);
    g.pick(cast(first));
    g.pass_both();
    g.pick(Opt::PlayLand(land));
    // One at a time: two of a card in one graveyard are one choice.
    let second = buried(&mut g, them, BEAST.name, Zone::Library);
    let other_land = buried(&mut g, them, LAND.name, Zone::Library);
    assert!(!g.offers_cast(second));
    g.give(me, DIGGER.name, Zone::Battlefield);
    assert!(g.offers_cast(second));
    assert!(
        !plays_land(&mut g, other_land),
        "the turn has one land play"
    );
}

/// "Once you begin to cast a spell this way, losing control of Coram won't affect it."
#[test]
fn the_spell_goes_on_without_the_permanent() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let digger = g.give(me, DIGGER.name, Zone::Battlefield);
    let beast = buried(&mut g, them, BEAST.name, Zone::Library);
    g.pick(cast(beast));
    g.s.move_object(&mut g.x.events, digger, Zone::Graveyard, Place::Top)
        .unwrap();
    g.pass_both();
    assert_eq!(g.s.object(beast).zone(), Zone::Battlefield);
}

#[test]
fn another_players_turn_and_another_players_permanent_allow_nothing() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(them, DIGGER.name, Zone::Battlefield);
    let beast = buried(&mut g, me, BEAST.name, Zone::Library);
    assert!(!g.offers_cast(beast));
    g.current();
    assert!(castable_from_graveyard(&g.s, &g.t, me).is_empty());
    assert!(castable_from_graveyard(&g.s, &g.t, them).is_empty());
}

#[test]
fn a_shared_graveyard_gives_one_land_and_one_spell_a_turn() {
    use crate::SHARED_ZONES_FORMAT;
    use crate::facade::replacement::event::{self, Reason};
    use crate::facade::state::{State, ZoneKey};
    use crate::facade::{Replay, Scratch, TurnStep, apply};
    use vellum_kernel::table::GameTable;

    let deck: &Decklist = &[(20, LAND.name), (20, DIGGER.name), (20, BEAST.name)];
    let t = GameTable::new(SHARED_ZONES_FORMAT, &CARDS, [deck, &[]]).unwrap();
    let mut s: State = State::new(&t, 7, Profile::EXACT).unwrap();
    crate::begin(&t, &mut s);
    let mut x = Scratch::new();
    for slot in crate::fixture_slots(s.zone(ZoneKey::Of(Seat::P1, Zone::Hand))) {
        s.move_object(&mut x.events, slot, Zone::Library, Place::Bottom)
            .unwrap();
    }
    let find_in_lib = |s: &State, name: &str| {
        s.library(Seat::P0)
            .iter()
            .copied()
            .find(|&slot| s.permanent_name(&t, slot) == name)
            .unwrap()
    };
    let digger = find_in_lib(&s, DIGGER.name);
    let land = find_in_lib(&s, LAND.name);
    let beast = find_in_lib(&s, BEAST.name);
    event::move_one_by(
        &mut s,
        &t,
        &mut x.events,
        Seat::P1,
        digger,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    for slot in [land, beast] {
        s.move_object(&mut x.events, slot, Zone::Graveyard, Place::Top)
            .unwrap();
        s.remember_put_into_graveyard(slot, Zone::Library).unwrap();
    }
    {
        let mut board = s.board();
        board.set_active(Seat::P1);
        board.set_step(TurnStep::PrecombatMain);
        board.set_priority(Seat::P1);
    }
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut x.events).unwrap();

    let shown = castable_from_graveyard(&s, &t, Seat::P1);
    assert!(shown.contains(land) && shown.contains(beast));

    let d = crate::facade::engine::decision(&s, &t, &mut x.events).unwrap();
    let ix = (0..d.len())
        .find(|&i| d.candidates.option(Choice(i as u16)) == Some(Opt::PlayLand(land)))
        .expect("P1 should be offered the milled land from the shared graveyard");
    apply(&mut s, &t, &mut x, &mut Replay, Choice(ix as u16));
    assert_eq!(s.controller(land), Seat::P1);

    let d = crate::facade::engine::decision(&s, &t, &mut x.events).unwrap();
    let ix = (0..d.len())
        .find(|&i| d.candidates.option(Choice(i as u16)) == Some(cast(beast)))
        .expect("P1 should still be offered the milled spell from the shared graveyard");
    apply(&mut s, &t, &mut x, &mut Replay, Choice(ix as u16));
    assert_eq!(s.object(beast).zone(), Zone::Stack);
}

#[test]
fn a_land_or_a_spell_of_your_own_graveyard_is_the_one_use_of_the_turn() {
    for land_first in [true, false] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        g.give(me, SCAVENGER.name, Zone::Battlefield);
        let land = buried(&mut g, me, LAND.name, Zone::Library);
        let beast = buried(&mut g, me, BEAST.name, Zone::Library);
        let theirs = buried(&mut g, them, LAND.name, Zone::Library);
        assert!(g.offers_cast(beast) && plays_land(&mut g, land));
        assert!(!plays_land(&mut g, theirs), "only your own graveyard");
        if land_first {
            g.pick(Opt::PlayLand(land));
            assert!(!g.offers_cast(beast));
        } else {
            g.pick(cast(beast));
            g.pass_both();
            assert!(!plays_land(&mut g, land));
        }
        // Another permanent with the ability is another use.
        g.give(me, SCAVENGER.name, Zone::Battlefield);
        if land_first {
            assert!(g.offers_cast(beast));
        } else {
            assert!(plays_land(&mut g, land));
        }
    }
}

/// The two permissions differ in what using one leaves, so the player says which the land uses, and
/// with the one that has an allowance for a land alone both spells are left.
#[test]
fn a_land_may_use_the_permission_that_leaves_the_spell() {
    let mut g = game();
    let me = g.me;
    g.give(me, SCAVENGER.name, Zone::Battlefield);
    let digger = g.give(me, DIGGER.name, Zone::Battlefield);
    let land = buried(&mut g, me, LAND.name, Zone::Library);
    let first = buried(&mut g, me, BEAST.name, Zone::Library);
    g.pick(Opt::PlayLand(land));
    g.pick(Opt::Object(digger));
    // The digger's spell and the scavenger's one play are both left.
    g.pick(cast(first));
    g.pick(Opt::Object(digger));
    g.pass_both();
    let second = buried(&mut g, me, BEAST.name, Zone::Library);
    assert!(g.offers_cast(second));
    g.pick(cast(second));
    g.pass_both();
    let third = buried(&mut g, me, BEAST.name, Zone::Library);
    assert!(!g.offers_cast(third));
}
