//! Playing for ante (CR 407): what each player antes as the game starts, who sees it, which
//! tables can't be played for ante, and what becomes of the ante of a player who leaves.

use std::hash::{DefaultHasher, Hash as _, Hasher as _};

use crate::facade::bitboard::Bitboard;
use crate::facade::card::{FaceIx, Purpose};
use crate::facade::ids::{LargeCardIx, Seat, SlotId as _};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, Decklist, GameTable, Large, Profile, Replay, Scratch, Small,
    State, Step, apply, concede, next,
};
use crate::{LAND, SPELL_A};
use vellum_kernel::Misfit;
use vellum_kernel::event::Sink;
use vellum_kernel::format::Format;

static CARDS: CardTable = CardTable::new(&[&LAND, &SPELL_A]);
const DECK: &Decklist = &[(20, "Test Land"), (20, "Test Spell A")];
const LEADER: &Decklist = &[(1, "Test Spell A")];

fn table(format: Format, decks: &[&Decklist]) -> GameTable {
    let mut t = GameTable::for_seats(format, &CARDS, decks, &[]).unwrap();
    t.play_for_ante();
    t
}

fn decide(t: &GameTable, s: &mut State<Large>) -> Decision<Large> {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

fn answer(t: &GameTable, s: &mut State<Large>, choice: Choice) {
    apply(s, t, &mut Scratch::new(), &mut Replay, choice);
}

/// A game for ante at its first mulligan question.
fn dealt(t: &GameTable, seed: u64) -> State<Large> {
    let mut s = State::<Large>::deal(t, seed, Profile::EXACT).unwrap();
    assert!(s.ante_zone().is_empty(), "anted before the coin flip");
    assert_eq!(decide(t, &mut s).prompt.purpose, Purpose::PlayOrDraw);
    answer(t, &mut s, Choice(0));
    assert_eq!(decide(t, &mut s).prompt.purpose, Purpose::Mulligan);
    s
}

/// CR 800.4n holds for a commander too: that of a player who left stays in the ante zone when
/// the game restarts, while the others go to the command zone.
#[test]
fn a_departed_players_commander_stays_in_the_ante_zone_through_a_restart() {
    let mut t =
        GameTable::with_commanders(Format::COMMANDER, &CARDS, &[DECK; 3], &[LEADER; 3], &[])
            .unwrap();
    t.play_for_ante();
    let mut s = dealt(&t, 2);
    let commander = s.commanders_of(Seat::P1).sorted(|slot| slot)[0];
    s.move_object(&mut Sink::off(), commander, Zone::Ante, Place::Top)
        .unwrap();
    concede(&mut s, &t, &mut Scratch::new(), Seat::P1);
    s.restart(&t, Seat::P0, Bitboard::EMPTY).unwrap();
    s.check_invariants(&t).unwrap();
    assert!(s.ante_zone().contains(commander));
    assert_eq!(s.ante_zone().count(), 2);
    assert_eq!(s.command_zone().count(), 2);
}

/// The one card that `owner` has in the ante zone.
fn anted(s: &State<Large>, owner: Seat) -> <Large as crate::facade::Layout>::Slot {
    let theirs = s
        .in_zone(Zone::Ante)
        .filter(|slot| s.object(slot).owner() == Some(owner));
    assert_eq!(theirs.count(), 1, "{owner:?}");
    theirs.sorted(|slot| slot)[0]
}

fn hash(s: &State<Large>) -> u64 {
    let mut hasher = DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn each_player_antes_the_top_card_of_their_library_before_the_opening_hands() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    let before = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    let s = dealt(&t, 3);
    s.check_invariants(&t).unwrap();
    for player in s.players().in_seat_order() {
        let card = anted(&s, player);
        assert_eq!(before.library_cards_from_top(player).next(), Some(card));
        assert_eq!(s.zone(ZoneKey::Of(player, Zone::Hand)).count(), 7);
        assert_eq!(s.library(player).len(), 32);
        for viewer in s.players().in_seat_order() {
            assert!(s.knows(viewer, card), "{viewer:?} can't see {player:?}'s");
        }
    }
}

#[test]
fn a_mulligan_antes_nothing_more() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    let mut s = dealt(&t, 5);
    let ante = s.ante_zone();
    let mut mulligans = 0;
    loop {
        let d = decide(&t, &mut s);
        let choice = match d.prompt.purpose {
            Purpose::Mulligan if s.player(d.player).mulligans() < 2 => {
                mulligans += 1;
                Choice(1)
            }
            Purpose::Mulligan | Purpose::PutOnBottom => Choice(0),
            _ => break,
        };
        answer(&t, &mut s, choice);
    }
    assert_eq!(mulligans, 4);
    assert_eq!(s.ante_zone(), ante);
    assert_eq!(ante.count(), 2);
    s.check_invariants(&t).unwrap();
}

#[test]
fn a_player_with_no_library_antes_nothing() {
    let t = table(Format::CONSTRUCTED, &[DECK, &[]]);
    let s = dealt(&t, 1);
    assert_eq!(s.ante_zone().count(), 1);
    anted(&s, Seat::P0);
}

#[test]
fn small_and_the_shared_deck_refuse_a_table_for_ante() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    assert_eq!(
        State::<Small>::deal(&t, 0, Profile::EXACT).err(),
        Some(Misfit::Ante)
    );
    assert_eq!(
        dealt(&t, 0).try_relayout::<Small>(&t).err(),
        Some(Misfit::Ante)
    );

    let shared = table(Format::SHARED_DECK, &[DECK, &[]]);
    assert_eq!(
        State::<Small>::deal(&shared, 0, Profile::EXACT).err(),
        Some(Misfit::AnteShared)
    );
    assert_eq!(
        State::<Large>::deal(&shared, 0, Profile::EXACT).err(),
        Some(Misfit::AnteShared)
    );
}

#[test]
fn a_game_not_for_ante_antes_nothing() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let s = dealt(&t, 3);
    assert!(s.ante_zone().is_empty());
    for player in s.players().in_seat_order() {
        assert_eq!(s.library(player).len(), 33);
    }
}

#[test]
fn a_copy_of_the_game_keeps_the_ante_zone_and_its_hash_reads_it() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    let s = dealt(&t, 3);
    let copy = s.try_relayout::<Large>(&t).unwrap();
    assert_eq!(copy, s);
    assert_eq!(copy.ante_zone(), s.ante_zone());
    assert_eq!(hash(&copy), hash(&s));
}

#[test]
fn a_card_put_back_from_the_ante_zone_leaves_it() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    let mut s = dealt(&t, 3);
    let card = anted(&s, Seat::P1);
    s.move_object(&mut Sink::off(), card, Zone::Graveyard, Place::Top)
        .unwrap();
    s.check_invariants(&t).unwrap();
    assert_eq!(s.ante_zone().count(), 1);
    assert_eq!(s.graveyard(Seat::P1), [card]);
}

/// CR 704.5d: "If a token is in a zone other than the battlefield, it ceases to exist."
#[test]
fn a_token_in_the_ante_zone_ceases_to_exist() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    let mut s = dealt(&t, 3);
    while decide(&t, &mut s).prompt.purpose == Purpose::Mulligan {
        answer(&t, &mut s, Choice(0));
    }
    let land = t.index_named::<LargeCardIx>("Test Land").unwrap();
    let token = s
        .board()
        .place_token(Seat::P0, land, FaceIx::FRONT, &[])
        .unwrap();
    s.move_object(&mut Sink::off(), token, Zone::Ante, Place::Top)
        .unwrap();
    assert!(s.ante_zone().contains(token));
    // Passing priority has state-based actions checked.
    answer(&t, &mut s, Choice(0));
    decide(&t, &mut s);
    assert_eq!(s.object(token).zone(), Zone::Nowhere);
    assert_eq!(s.ante_zone().count(), 2);
}

/// CR 800.4n: "When a player leaves the game, objects that player owns in the ante zone do not
/// leave the game." They stay through a restart too, while the players still in the game take
/// theirs back into their libraries (CR 728.2).
#[test]
fn a_player_who_leaves_leaves_their_card_in_the_ante_zone() {
    let t = table(Format::CONSTRUCTED, &[DECK; 3]);
    let mut s = dealt(&t, 9);
    let left = anted(&s, Seat::P1);
    concede(&mut s, &t, &mut Scratch::new(), Seat::P1);
    assert_eq!(s.outcome(), None);
    assert!(!s.players().contains(Seat::P1));
    s.check_invariants(&t).unwrap();
    assert_eq!(s.ante_zone().count(), 3);
    assert_eq!(anted(&s, Seat::P1), left);

    s.restart(&t, Seat::P0, Bitboard::EMPTY).unwrap();
    s.check_invariants(&t).unwrap();
    assert_eq!(s.ante_zone().sorted(|slot| slot), [left]);
    assert_eq!(s.object(left).owner(), Some(Seat::P1));
    for viewer in s.players().in_seat_order() {
        assert!(s.knows(viewer, left));
        assert_eq!(s.library(viewer).len(), 40);
    }
    for slot in <Large as crate::facade::Layout>::Slot::all() {
        let object = s.object(slot);
        if object.owner() == Some(Seat::P1) && slot != left {
            assert_eq!(object.zone(), Zone::Nowhere);
        }
    }
}
