//! Changes of owner in a game for ante (CR 407): a card's new owner in each zone, through a
//! restart and out of a subgame, and what a finished game reports ([`State::settlement`]).

use crate::facade::bitboard::Bitboard;
use crate::facade::card::FaceIx;
use crate::facade::ids::{LargeCardIx, LargeSlot, Seat, SlotId as _};
use crate::facade::rng::SplitMix64;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Decklist, GameTable, Large, Outcome, Profile, Scratch, State, TurnStep, concede,
    observe, rederive,
};
use crate::subgames::{SUBGAME, cast_from_position, play_until_depth};
use crate::{COMMANDER_FORMAT, LAND, SPELL_A};
use vellum_kernel::event::Sink;
use vellum_kernel::format::Format;

static CARDS: CardTable = CardTable::new(&[&LAND, &SPELL_A, &SUBGAME]);
const LANDS: &Decklist = &[(20, "Test Land")];
/// Twenty cards, of which one can be told from the lands.
const MARKED: &Decklist = &[(19, "Test Land"), (1, "Test Spell A")];
const MARK: &str = "Test Spell A";
const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const P2: Seat = Seat::P2;

fn table(decks: &[&Decklist]) -> GameTable {
    let mut t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, decks, &[]).unwrap();
    t.play_for_ante();
    t
}

/// A turn of the first player, with every card still in its library.
fn position(t: &GameTable) -> State<Large> {
    let mut s = State::<Large>::deal(t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(3, P0, TurnStep::PrecombatMain);
    s
}

fn to(s: &mut State<Large>, card: LargeSlot, zone: Zone) {
    s.move_object(&mut Sink::off(), card, zone, Place::Top)
        .unwrap();
}

/// The one card of its name that `owner` has, wherever it is.
fn marked(s: &State<Large>, t: &GameTable, owner: Seat) -> LargeSlot {
    let mut found = LargeSlot::all().filter(|&slot| {
        s.object(slot).owner() == Some(owner) && s.definition_name(t, slot) == MARK
    });
    let slot = found.next().expect("the marked card");
    assert_eq!(found.next(), None);
    slot
}

fn check(s: &mut State<Large>, t: &GameTable) {
    rederive(s, t).unwrap();
    s.check_invariants(t).unwrap();
}

/// The settlement by card name.
fn settled(s: &State<Large>, t: &GameTable) -> Vec<(&'static str, Seat, Seat)> {
    (s.settlement().iter())
        .map(|c| (t.def(c.card).name, c.from, c.to))
        .collect()
}

#[test]
fn a_card_goes_to_its_new_owners_zones_from_every_zone() {
    let t = table(&[LANDS, MARKED]);
    for zone in [
        Zone::Hand,
        Zone::Library,
        Zone::Graveyard,
        Zone::Exile,
        Zone::Battlefield,
        Zone::Ante,
    ] {
        for next in [Zone::Hand, Zone::Library, Zone::Graveyard, Zone::Exile] {
            let mut s = position(&t);
            let card = marked(&s, &t, P1);
            if zone != Zone::Library {
                to(&mut s, card, zone);
            }
            let before = s.object_ref(card);
            s.set_card_owner(card, P0).unwrap();
            assert_eq!(s.object(card).owner(), Some(P0), "{zone:?}");
            assert_eq!(s.object(card).zone(), zone);
            assert_eq!(s.object_ref(card), before, "{zone:?}: another object");
            assert_eq!(s.first_owner(card), Some(P1));
            if zone == Zone::Battlefield {
                rederive(&mut s, &t).unwrap();
                assert_eq!(s.controller(card), P1, "a change of control");
                check(&mut s, &t);
            }
            if zone == next {
                continue;
            }
            to(&mut s, card, next);
            check(&mut s, &t);
            assert!(s.zone(ZoneKey::Of(P0, next)).contains(card), "{zone:?}");
            assert!(!s.zone(ZoneKey::Of(P1, next)).contains(card), "{zone:?}");
        }
    }
}

/// CR 407.3 speaks of "a card's owner", and a token is no card.
#[test]
fn a_token_keeps_its_owner() {
    let t = table(&[LANDS, LANDS]);
    let mut s = position(&t);
    let land = t.index_named::<LargeCardIx>("Test Land").unwrap();
    let token = s.board().place_token(P1, land, FaceIx::FRONT, &[]).unwrap();
    s.set_card_owner(token, P0).unwrap();
    assert_eq!(s.object(token).owner(), Some(P1));
    check(&mut s, &t);
}

/// Every deal of identities among the slots of a library takes a card's first owner with it.
#[test]
fn the_first_owner_follows_the_card_through_shuffles() {
    let t = table(&[LANDS, MARKED]);
    let mut s = position(&t);
    let card = marked(&s, &t, P1);
    s.set_card_owner(card, P0).unwrap();
    let mut slots = Vec::new();
    for round in 0..12 {
        let library = s.library(P0).to_vec();
        match round % 3 {
            0 => s.shuffle_library(P0).unwrap(),
            1 => {
                let above = library[..3].iter().copied().collect();
                s.shuffle_library_under(P0, above).unwrap();
            }
            _ => {
                let (card, among) = (marked(&s, &t, P0), library.iter().copied().collect());
                s.arrange_lowest(card, among, P0).unwrap();
            }
        }
        let now = marked(&s, &t, P0);
        slots.push(now);
        for &slot in s.library(P0) {
            let first = if slot == now { P1 } else { P0 };
            assert_eq!(s.first_owner(slot), Some(first), "round {round}");
        }
        check(&mut s, &t);
    }
    slots.dedup();
    assert!(slots.len() > 4, "the shuffles kept the card in its slot");
    // A viewer who can't see the library learns nothing from which slot has the first owner.
    let mut rng = SplitMix64::new(7);
    let mut sampled = Vec::new();
    for _ in 0..8 {
        let hidden = observe(&s, &t, &mut Scratch::new(), P1).determinize(&t, &mut rng);
        assert_eq!(hidden.library(P0).len(), 21);
        hidden.check_invariants(&t).unwrap();
        let card = marked(&hidden, &t, P0);
        for &slot in hidden.library(P0) {
            let first = if slot == card { P1 } else { P0 };
            assert_eq!(hidden.first_owner(slot), Some(first));
        }
        sampled.push(card);
    }
    sampled.dedup();
    assert!(sampled.len() > 2, "the samples kept the card in its slot");
    s.end_game(Outcome::Win(P1));
    assert_eq!(settled(&s, &t), [(MARK, P1, P0)]);
}

/// CR 728.2: "Ownership of cards in the new game doesn't change, regardless of their location
/// when the new game begins."
#[test]
fn a_change_of_owner_outlives_a_restart() {
    let t = table(&[LANDS, MARKED]);
    for zone in [Zone::Library, Zone::Exile, Zone::Ante] {
        let mut s = position(&t);
        let card = marked(&s, &t, P1);
        s.set_card_owner(card, P0).unwrap();
        if zone != Zone::Library {
            to(&mut s, card, zone);
        }
        let mut carried = Bitboard::EMPTY;
        if zone == Zone::Exile {
            carried.insert(card);
        }
        for _ in 0..3 {
            s.restart(&t, P1, carried).unwrap();
            check(&mut s, &t);
            assert!(s.ante_zone().is_empty());
            let exiled = usize::from(zone == Zone::Exile);
            assert_eq!(s.library(P0).len(), 21 - exiled);
            assert_eq!(s.library(P1).len(), 19);
        }
        let card = marked(&s, &t, P0);
        assert_eq!(s.first_owner(card), Some(P1));
        s.end_game(Outcome::Draw);
        assert_eq!(settled(&s, &t), [(MARK, P1, P0)]);
    }
}

/// A restart keeps the cards of a player who left out of the new game, whichever deck they came
/// from, and their own old card stays in the game with its new owner.
#[test]
fn a_restart_deals_by_owner_after_a_player_left() {
    let t = table(&[LANDS, MARKED, MARKED]);
    let mut s = position(&t);
    let (first, second) = (marked(&s, &t, P1), marked(&s, &t, P2));
    s.set_card_owner(first, P0).unwrap();
    s.set_card_owner(second, P1).unwrap();
    concede(&mut s, &t, &mut Scratch::new(), P1);
    assert_eq!(s.object(second).zone(), Zone::Nowhere);
    s.restart(&t, P0, Bitboard::EMPTY).unwrap();
    check(&mut s, &t);
    assert_eq!(s.library(P0).len(), 21);
    assert_eq!(s.library(P2).len(), 19);
    concede(&mut s, &t, &mut Scratch::new(), P2);
    assert_eq!(s.outcome(), Some(Outcome::Win(P0)));
    let mut settled = settled(&s, &t);
    settled.sort_unstable_by_key(|&(_, from, _)| from.index());
    assert_eq!(settled, [(MARK, P1, P0), (MARK, P2, P1)]);
}

#[test]
fn a_commander_that_changes_owner_keeps_its_casts() {
    const LEADER: &Decklist = &[(1, "Test Spell A")];
    let mut t =
        GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &[LANDS; 3], &[LEADER; 3], &[])
            .unwrap();
    t.play_for_ante();
    let mut s = position(&t);
    let own = s.commanders_of(P1).sorted(|slot| slot)[0];
    let other = s.commanders_of(P0).sorted(|slot| slot)[0];
    s.set_commander_casts(own, 2);
    s.set_commander_casts(other, 1);
    s.set_card_owner(other, P1).unwrap();
    assert_eq!(s.commanders_of(P1).count(), 2);
    assert_eq!((s.casts(own), s.casts(other)), (2, 1));
    s.restart(&t, P0, Bitboard::EMPTY).unwrap();
    check(&mut s, &t);
    assert_eq!(s.object(other).owner(), Some(P1));
    assert_eq!(s.command_zone().count(), 3);

    // In a subgame, which P2 wins with the commander in the ante.
    let mut inner = s.deal_subgame(t.format()).unwrap();
    to(&mut inner, other, Zone::Ante);
    s.enter_subgame(inner).unwrap();
    s.keep_subgame_owners(Some(P2)).unwrap();
    s.leave_subgame();
    check(&mut s, &t);
    assert_eq!(s.object(other).owner(), Some(P2));
    assert_eq!(s.object(other).zone(), Zone::Command);
}

/// CR 407.2: "the winner becomes the owner of all the cards in the ante zone", and CR 730.5 puts
/// each card into its owner's main-game library.
#[test]
fn the_winner_of_a_subgame_gets_its_ante_in_their_library() {
    let (own, few): (&Decklist, &Decklist) =
        (&[(1, SUBGAME.name), (14, "Test Land")], &[(5, MARK)]);
    let t = table(&[own, few]);
    let mut s = position(&t);
    let spell = (s.library(P0).iter().copied())
        .find(|&slot| s.definition_name(&t, slot) == SUBGAME.name)
        .unwrap();
    s.board().place(spell, Zone::Hand).unwrap();
    let mut scratch = Scratch::new();
    cast_from_position(&mut s, &t, &mut scratch);
    play_until_depth(&mut s, &t, &mut scratch, 1);
    assert_eq!(s.ante_zone().count(), 2);
    assert!(s.settlement().is_empty());
    // P1 has too few cards for an opening hand, so loses the subgame.
    play_until_depth(&mut s, &t, &mut scratch, 0);
    s.check_invariants(&t).unwrap();
    assert!(s.ante_zone().is_empty());
    assert_eq!(s.library(P0).len() + s.hand_size(P0) as usize, 15);
    assert_eq!(s.library(P1).len() + s.hand_size(P1) as usize, 4);
    marked(&s, &t, P0);
    assert!(s.settlement().is_empty(), "the main game goes on");
    concede(&mut s, &t, &mut scratch, P1);
    assert_eq!(settled(&s, &t), [(MARK, P1, P0)]);
}

/// A subgame played by hand: `P0` has `P1`'s marked card in the main game already.
fn stolen_then_subgame(t: &GameTable) -> State<Large> {
    let mut s = position(t);
    let card = marked(&s, t, P1);
    s.set_card_owner(card, P0).unwrap();
    s.shuffle_library(P0).unwrap();
    let inner = s.deal_subgame(t.format()).unwrap();
    s.enter_subgame(inner).unwrap();
    s
}

#[test]
fn a_subgame_gives_each_card_back_to_whoever_owns_it_as_it_ends() {
    let t = table(&[LANDS, MARKED]);
    // Drawn, the subgame changes nothing: the card stays P0's.
    // Won by P1 with the card in the ante, it gives the card back to its first owner.
    for (winner, owner) in [(None, P0), (Some(P0), P0), (Some(P1), P1)] {
        let mut s = stolen_then_subgame(&t);
        let card = marked(&s, &t, P0);
        assert_eq!(s.first_owner(card), Some(P1));
        to(&mut s, card, Zone::Ante);
        s.keep_subgame_owners(winner).unwrap();
        s.leave_subgame();
        check(&mut s, &t);
        let card = marked(&s, &t, owner);
        assert_eq!(s.object(card).zone(), Zone::Library);
        assert_eq!(s.first_owner(card), Some(P1));
        assert_eq!(s.library(owner).len(), if owner == P0 { 21 } else { 20 });
        s.end_game(Outcome::Draw);
        let moved: &[_] = if owner == P0 { &[(MARK, P1, P0)] } else { &[] };
        assert_eq!(settled(&s, &t), moved);
    }
}

#[test]
fn the_ante_is_the_winners_and_nobodys_in_a_draw() {
    let t = table(&[LANDS, MARKED, LANDS]);
    let mut s = position(&t);
    let marked = marked(&s, &t, P1);
    to(&mut s, marked, Zone::Ante);
    let own = s.library(P0)[0];
    to(&mut s, own, Zone::Ante);
    assert!(s.settlement().is_empty(), "the game goes on");
    for (outcome, expected) in [
        (Outcome::Win(P0), &[(MARK, P1, P0)][..]),
        (
            Outcome::Win(P2),
            &[("Test Land", P0, P2), (MARK, P1, P2)][..],
        ),
        (Outcome::Draw, &[][..]),
    ] {
        let mut s = s.clone();
        s.end_game(outcome);
        assert_eq!(settled(&s, &t), expected, "{outcome:?}");
    }
}

#[test]
fn a_card_that_went_back_to_its_first_owner_is_not_settled() {
    let t = table(&[LANDS, MARKED]);
    let mut s = position(&t);
    let card = marked(&s, &t, P1);
    s.set_card_owner(card, P0).unwrap();
    s.shuffle_library(P0).unwrap();
    let card = marked(&s, &t, P0);
    s.set_card_owner(card, P1).unwrap();
    check(&mut s, &t);
    // The slot is one of P0's deck and holds P1's card, which nobody took from anyone.
    s.restart(&t, P0, Bitboard::EMPTY).unwrap();
    check(&mut s, &t);
    assert_eq!((s.library(P0).len(), s.library(P1).len()), (20, 20));
    let copy = s.try_relayout::<Large>(&t).unwrap();
    assert_eq!(copy, s);
    s.end_game(Outcome::Win(P0));
    assert_eq!(settled(&s, &t), []);
}

/// A card that a wish brought into the game counts under the player who brought it, though its
/// slot is another object's once its new owner has left the game with it.
#[test]
fn a_sideboard_card_is_settled_under_whoever_brought_it() {
    let mut t = GameTable::for_seats(
        Format::CONSTRUCTED,
        &CARDS,
        &[LANDS; 3],
        &[&[], &[(1, MARK)], &[]],
    )
    .unwrap();
    t.play_for_ante();
    let mut s = position(&t);
    let wished = s.prepare_sideboard_card(&t, P1, 0).unwrap().unwrap();
    to(&mut s, wished, Zone::Exile);
    s.set_card_owner(wished, P2).unwrap();
    to(&mut s, wished, Zone::Graveyard);
    check(&mut s, &t);
    let mut stays = s.clone();
    stays.restart(&t, P0, Bitboard::EMPTY).unwrap();
    check(&mut stays, &t);
    assert_eq!(stays.library(P2).len(), 21);
    stays.end_game(Outcome::Draw);
    assert_eq!(settled(&stays, &t), [(MARK, P1, P2)]);

    concede(&mut s, &t, &mut Scratch::new(), P2);
    let land = t.index_named::<LargeCardIx>("Test Land").unwrap();
    let token = s.board().place_token(P0, land, FaceIx::FRONT, &[]).unwrap();
    assert_eq!(token, wished, "the slot is free again");
    check(&mut s, &t);
    assert!(settled(&s, &t).is_empty());
    concede(&mut s, &t, &mut Scratch::new(), P1);
    assert_eq!(settled(&s, &t), [(MARK, P1, P2)]);
}
