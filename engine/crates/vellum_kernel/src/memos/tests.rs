//! The Memos store's tests: what ends a memo, what it tells apart, what it keeps across
//! layouts and when it is full.

use vellum_card::{CardDef, Face, ObjectAbility, Types};

use super::*;
use crate::chosen::ChosenValue;
use crate::event::Sink;
use crate::format::Format;
use crate::layout::{Large, Table};
use crate::object::Derived;
use crate::player_set::PlayerSet;
use crate::profile::Profile;
use crate::rule_changes::Rules;
use crate::table::CardTable;
use crate::zone::Place;
use crate::{LargeSlot, Seat, Slot};

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&BEAR]);

const KICKED: Memo = Memo::Paid(CastingKinds::NONE.with(CastingKind::Kicker));

/// A game of bears, and `n` of the first player's on the battlefield.
fn bears(n: usize) -> (GameTable, State, Vec<Slot>) {
    let t = GameTable::new(
        Format::CONSTRUCTED,
        &CARDS,
        [&[(40, "Test Bear")], &[(40, "Test Bear")]],
    )
    .unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    let slots: Vec<Slot> = s.library(Seat::P0)[..n].to_vec();
    for &slot in &slots {
        s.board().place(slot, Zone::Battlefield).unwrap();
    }
    (t, s, slots)
}

/// Stores layer results with no continuous effect, as the rules' recompute would.
fn derive<L: Layout>(t: &GameTable, s: &mut State<L>) {
    let Some(mut cache) = s.rederive() else {
        return;
    };
    for i in 0..cache.battlefield().len() {
        let what = cache.copiable(cache.battlefield()[i]);
        cache.results()[i] = Derived {
            power: what.power(t),
            toughness: what.toughness(t),
            types: what.face(t).types,
            ..Derived::default()
        };
    }
    cache.finish(
        (crate::event::Listens::NONE, crate::event::Replaces::NONE),
        Table::filled(Rules::NONE),
        crate::static_ability::Inputs::NONE,
        false,
        crate::derive::ManaChanges::default(),
        crate::bitboard::Bitboard::EMPTY,
    );
}

#[test]
fn a_memo_ends_as_its_permanent_changes_zones() {
    let (t, mut s, slots) = bears(2);
    let (kicked, other) = (slots[0], slots[1]);
    derive(&t, &mut s);
    s.remember(kicked, KICKED).unwrap();
    // The layers may read a cost paid, so their results are stale; they read no X.
    assert!(s.is_derived_stale());
    derive(&t, &mut s);
    s.remember(kicked, Memo::X(3)).unwrap();
    s.remember(other, Memo::X(1)).unwrap();
    assert!(!s.is_derived_stale());
    assert!(s.paid(kicked, CastingKind::Kicker));
    assert!(!s.paid(kicked, CastingKind::Evoke));
    assert!(!s.paid(other, CastingKind::Kicker));
    assert_eq!((s.x_of(kicked), s.x_of(other)), (3, 1));
    assert_eq!(s.check_stores(&t), Ok(()));
    // A checkpoint of the board loses nothing a later turn reads.
    assert_eq!(s.stores_lingering(&t), None);

    // The object the card becomes remembers nothing, wherever it goes, back to the
    // battlefield included; the other permanent's memo stays.
    s.move_object(&mut Sink::off(), kicked, Zone::Graveyard, Place::Top)
        .unwrap();
    assert!(!s.paid(kicked, CastingKind::Kicker));
    assert_eq!((s.x_of(kicked), s.x_of(other)), (0, 1));
    assert!(!s.keyed.contains(kicked) && s.keyed.contains(other));
    assert_eq!(s.memos(kicked).iter().count(), 0);
    assert_eq!(s.check_stores(&t), Ok(()));
    s.move_object(&mut Sink::off(), kicked, Zone::Battlefield, Place::Top)
        .unwrap();
    assert!(!s.paid(kicked, CastingKind::Kicker));
    assert_eq!(s.x_of(kicked), 0);

    // With the last memo of a kind gone, the kind is absent again.
    s.move_object(&mut Sink::off(), other, Zone::Exile, Place::Top)
        .unwrap();
    assert_eq!(s.memos, Memos::empty());
    assert!(s.keyed.is_empty());
}

#[test]
fn mana_spent_stays_separate_by_source_mark() {
    let (t, mut s, slots) = bears(1);
    let slot = slots[0];
    s.add_mana_spent_from(slot, 0, 1).unwrap();
    s.add_mana_spent_from(slot, 1, 2).unwrap();
    s.add_mana_spent_from(slot, 0, 3).unwrap();

    assert_eq!(s.mana_spent_from(slot, 0), 4);
    assert_eq!(s.mana_spent_from(slot, 1), 2);
    assert_eq!(s.check_stores(&t), Ok(()));
}

#[test]
fn chosen_names_omit_unknown_names_and_phased_out_permanents() {
    let (t, mut s, slots) = bears(2);
    let card = t.index_of(&BEAR).unwrap();
    let known = ChosenValue::Name(Some(card));
    s.remember(slots[0], Memo::Chosen(known)).unwrap();
    s.remember(slots[1], Memo::Chosen(ChosenValue::Name(None)))
        .unwrap();
    derive(&t, &mut s);

    assert_eq!(
        s.chosen_names(&t).collect::<Vec<_>>(),
        [(slots[0], BEAR.name)]
    );
    s.phase_out(&t, s.permanents_in(Bitboard::single(slots[0])))
        .unwrap();
    assert_eq!(s.chosen(slots[0]), Some(known));
    assert_eq!(s.chosen_names(&t).next(), None);
}

#[test]
fn signature_tells_two_permanents_apart_by_a_memo() {
    let (t, mut s, slots) = bears(2);
    let (a, b) = (slots[0], slots[1]);
    let same = |t: &GameTable, s: &mut State| {
        derive(t, s);
        s.signature(a) == s.signature(b)
    };
    assert!(same(&t, &mut s));
    // Nothing else about a permanent says its spell was kicked.
    s.remember(a, KICKED).unwrap();
    assert_eq!(s.object(a).flags(), s.object(b).flags());
    assert!(!same(&t, &mut s));
    s.remember(b, KICKED).unwrap();
    assert!(same(&t, &mut s));
    s.remember(a, Memo::X(2)).unwrap();
    s.remember(b, Memo::X(3)).unwrap();
    assert!(!same(&t, &mut s));
}

#[test]
fn memos_survive_small_to_large_and_back() {
    let (t, mut small, slots) = bears(2);
    let paid = CastingKinds::NONE
        .with(CastingKind::Evoke)
        .with(CastingKind::Kicker);
    small.remember(slots[0], Memo::Paid(paid)).unwrap();
    small.remember(slots[1], Memo::X(5)).unwrap();
    derive(&t, &mut small);

    let mut large: State<Large> = small.widen();
    let wide = |slot: Slot| slot.to::<LargeSlot>().unwrap();
    assert_eq!(
        large.memos(wide(slots[0])).iter().collect::<Vec<_>>(),
        [Memo::Paid(paid)]
    );
    // The wide game reads by kind and ends a permanent's memos as the narrow one does.
    assert!(large.paid(wide(slots[0]), CastingKind::Evoke));
    assert!(!large.paid(wide(slots[0]), CastingKind::Impending));
    assert_eq!(large.x_of(wide(slots[1])), 5);
    assert_eq!(large.check_stores(&t), Ok(()));
    let back: State<Small> = large.relayout();
    assert_eq!(back, small);
    assert_eq!(back.memos.keys(), small.keyed);

    large
        .move_object(&mut Sink::off(), wide(slots[1]), Zone::Hand, Place::Top)
        .unwrap();
    assert_eq!(large.x_of(wide(slots[1])), 0);
    assert!(large.paid(wide(slots[0]), CastingKind::Kicker));
}

#[test]
fn memos_distinguish_dual_kickers_and_high_bit_alternatives() {
    let (t, mut s, slots) = bears(3);
    let first_only = CastingKinds::NONE.with(CastingKind::Kicker);
    let second_only = CastingKinds::NONE
        .with(CastingKind::SecondKicker)
        .with(CastingKind::Flashback);
    let both = CastingKinds::NONE
        .with(CastingKind::Kicker)
        .with(CastingKind::SecondKicker)
        .with(CastingKind::Mutate);
    s.remember(slots[0], Memo::Paid(first_only)).unwrap();
    s.remember(slots[1], Memo::Paid(second_only)).unwrap();
    s.remember(slots[2], Memo::Paid(both)).unwrap();

    assert!(s.paid(slots[0], CastingKind::Kicker));
    assert!(!s.paid(slots[0], CastingKind::SecondKicker));
    assert!(!s.paid(slots[1], CastingKind::Kicker));
    assert!(s.paid(slots[1], CastingKind::SecondKicker));
    assert!(s.paid(slots[1], CastingKind::Flashback));
    assert!(s.paid(slots[2], CastingKind::Kicker));
    assert!(s.paid(slots[2], CastingKind::SecondKicker));
    assert!(s.paid(slots[2], CastingKind::Mutate));
    assert_eq!(s.check_stores(&t), Ok(()));
}

#[test]
fn a_full_store_returns_full_and_a_wide_one_grows() {
    // Two memos for each of sixteen permanents fill the store.
    let (t, mut small, slots) = bears(MEMOS / 2 + 1);
    let mut large: State<Large> = small.widen();
    let wide = |slot: Slot| slot.to::<LargeSlot>().unwrap();
    let (&last, filling) = slots.split_last().unwrap();
    for &slot in filling {
        assert_eq!(small.remember(slot, KICKED), Ok(()));
        assert_eq!(small.remember(slot, Memo::X(1)), Ok(()));
        let paid = CastingKinds::NONE.with(CastingKind::Kicker);
        assert_eq!(large.remember(wide(slot), Memo::Paid(paid)), Ok(()));
        assert_eq!(large.remember(wide(slot), Memo::X(1)), Ok(()));
    }
    assert_eq!(small.remember(last, Memo::X(4)), Err(Full::here()));
    // What did not fit is in no index.
    assert_eq!(small.x_of(last), 0);
    assert!(!small.keyed.contains(last));
    assert_eq!(small.check_stores(&t), Ok(()));

    assert_eq!(large.remember(wide(last), Memo::X(4)), Ok(()));
    assert_eq!(large.x_of(wide(last)), 4);
    assert_eq!(
        large.fits::<Small>(&t),
        Err(Misfit::ListTooLong {
            list: "the memos",
            len: MEMOS + 1,
            capacity: MEMOS,
        })
    );
}

/// The `n`th card of the first player's library, exiled.
fn exiled(s: &mut State, n: usize) -> Slot {
    let slot = s.library(Seat::P0)[n];
    s.board().place(slot, Zone::Exile).unwrap();
    slot
}

#[test]
fn a_card_stays_exiled_with_the_object_that_exiled_it_and_not_a_new_one_in_its_slot() {
    let (t, mut s, slots) = bears(2);
    let (old, other) = (s.object_ref(slots[0]), s.object_ref(slots[1]));
    let (first, second, third) = (exiled(&mut s, 0), exiled(&mut s, 1), exiled(&mut s, 2));
    s.remember(first, Memo::linked(LinkKind::ExiledWith, old))
        .unwrap();
    s.remember(second, Memo::linked(LinkKind::ExiledWith, old))
        .unwrap();
    s.remember(third, Memo::linked(LinkKind::ExiledWith, other))
        .unwrap();
    derive(&t, &mut s);
    assert_eq!(
        s.linked(LinkKind::ExiledWith, old),
        [first, second].into_iter().collect()
    );
    assert_eq!(
        s.linked(LinkKind::ExiledWith, other),
        Bitboard::single(third)
    );
    assert_eq!(s.memos(first).exiled_with(), Some(old.slot));
    assert_eq!(s.memos(first).exiled_until(), None);
    assert_eq!(s.check_stores(&t), Ok(()));
    // Cards exiled with one object are alike; with another, not.
    assert_eq!(s.signature(first), s.signature(second));
    assert_ne!(s.signature(first), s.signature(third));

    // A card that leaves exile forgets what exiled it: it is a new object (CR 400.7).
    s.move_object(&mut Sink::off(), second, Zone::Hand, Place::Top)
        .unwrap();
    assert_eq!(s.linked(LinkKind::ExiledWith, old), Bitboard::single(first));

    // The source leaves: an ability of it still on the stack finds the card (CR 607.2a).
    s.move_object(&mut Sink::off(), old.slot, Zone::Graveyard, Place::Top)
        .unwrap();
    assert_eq!(s.linked(LinkKind::ExiledWith, old), Bitboard::single(first));
    derive(&t, &mut s);
    assert_eq!(s.check_stores(&t), Ok(()));

    // The card returns to the battlefield as a new object, which exiled nothing. The old
    // object's ability still finds its card; the board shows the card exiled with nothing.
    s.move_object(&mut Sink::off(), old.slot, Zone::Battlefield, Place::Top)
        .unwrap();
    let new = s.object_ref(old.slot);
    assert_eq!(s.linked(LinkKind::ExiledWith, old), Bitboard::single(first));
    assert!(s.linked(LinkKind::ExiledWith, new).is_empty());
    assert_eq!(s.memos(first).exiled_with(), None);
    assert_eq!(
        s.linked(LinkKind::ExiledWith, other),
        Bitboard::single(third)
    );
    derive(&t, &mut s);
    assert_eq!(s.check_stores(&t), Ok(()));

    // The new object exiles a card of its own, which the old one's ability never finds.
    let fourth = exiled(&mut s, 3);
    s.remember(fourth, Memo::linked(LinkKind::ExiledWith, new))
        .unwrap();
    assert_eq!(s.linked(LinkKind::ExiledWith, old), Bitboard::single(first));
    assert_eq!(
        s.linked(LinkKind::ExiledWith, new),
        Bitboard::single(fourth)
    );
    assert_eq!(s.memos(fourth).exiled_with(), Some(new.slot));
    derive(&t, &mut s);
    assert_eq!(s.check_stores(&t), Ok(()));
}

#[test]
fn a_spells_delayed_return_keeps_the_original_source_after_it_leaves_and_returns() {
    let (_, mut s, slots) = bears(1);
    let source = s.object_ref(slots[0]);
    let spell = s.library(Seat::P0)[0];
    s.move_object(&mut Sink::off(), spell, Zone::Stack, Place::Top)
        .unwrap();
    s.remember(spell, Memo::ReturnSource(Link::to(source)))
        .unwrap();
    for zone in [Zone::Graveyard, Zone::Battlefield] {
        s.move_object(&mut Sink::off(), source.slot, zone, Place::Top)
            .unwrap();
        assert_ne!(s.object_ref(source.slot), source);
        assert_eq!(s.return_source(spell), Some(source));
    }
    s.move_object(&mut Sink::off(), spell, Zone::Exile, Place::Top)
        .unwrap();
    assert_eq!(s.return_source(spell), None);
}

/// A link holds the low byte of its object's incarnation. The 256th object after it in the
/// same slot would share that byte, so the link ends as that object arrives rather than
/// read as a link to it.
#[test]
fn a_link_ends_before_a_later_object_in_its_slot_could_read_as_its_object() {
    let (t, mut s, slots) = bears(1);
    let old = s.object_ref(slots[0]);
    let card = exiled(&mut s, 0);
    s.remember(card, Memo::linked(LinkKind::ExiledWith, old))
        .unwrap();
    // Each round trip is two new objects; the last arrival is 256 objects after `old`.
    for _ in 0..128 {
        assert_eq!(s.linked(LinkKind::ExiledWith, old), Bitboard::single(card));
        s.move_object(&mut Sink::off(), old.slot, Zone::Graveyard, Place::Top)
            .unwrap();
        s.move_object(&mut Sink::off(), old.slot, Zone::Battlefield, Place::Top)
            .unwrap();
    }
    let now = s.object_ref(old.slot);
    assert_eq!(now.incarnation, old.incarnation + 256);
    assert!(s.linked(LinkKind::ExiledWith, now).is_empty());
    assert!(s.linked(LinkKind::ExiledWith, old).is_empty());
    assert!(s.memos(card).iter().next().is_none());
    derive(&t, &mut s);
    assert_eq!(s.check_stores(&t), Ok(()));
}

#[test]
fn what_exiled_a_card_survives_small_to_large_and_back() {
    let (t, mut small, slots) = bears(1);
    let card = exiled(&mut small, 0);
    let until = Memo::ExiledUntil(Link::to(small.object_ref(slots[0])));
    small.remember(card, until).unwrap();
    derive(&t, &mut small);
    // The permanent is on the battlefield, as the store's check holds it to be.
    assert_eq!(small.check_stores(&t), Ok(()));

    let large: State<Large> = small.widen();
    let wide = |slot: Slot| slot.to::<LargeSlot>().unwrap();
    assert_eq!(
        large.exiled_until(wide(slots[0])),
        Bitboard::single(wide(card))
    );
    assert_eq!(large.memos(wide(card)).exiled_until(), Some(wide(slots[0])));
    assert!(
        large
            .linked(LinkKind::ExiledWith, large.object_ref(wide(slots[0])))
            .is_empty()
    );
    assert_eq!(large.check_stores(&t), Ok(()));
    let back: State<Small> = large.relayout();
    assert_eq!(back, small);
}

/// A card exiled until a permanent leaves names that permanent by a [`Link`]. If the
/// permanent leaves without returning the card and a new object takes its slot, the card is
/// not exiled until the new one.
#[test]
fn a_card_exiled_until_a_permanent_leaves_is_not_exiled_until_a_new_object_in_its_slot() {
    let (t, mut s, slots) = bears(1);
    let source = slots[0];
    let card = exiled(&mut s, 0);
    let until = Memo::ExiledUntil(Link::to(s.object_ref(source)));
    s.remember(card, until).unwrap();
    assert_eq!(s.exiled_until(source), Bitboard::single(card));
    assert_eq!(s.memos(card).exiled_until(), Some(source));

    // The kernel's move returns nothing: that is the rules' (see CR 610.3).
    s.move_object(&mut Sink::off(), source, Zone::Graveyard, Place::Top)
        .unwrap();
    s.move_object(&mut Sink::off(), source, Zone::Battlefield, Place::Top)
        .unwrap();
    assert!(s.exiled_until(source).is_empty());
    assert_eq!(s.memos(card).exiled_until(), None);
    derive(&t, &mut s);
    assert_eq!(s.check_stores(&t), Ok(()));
}

/// The cards that went to exile together from a merged permanent name the permanent's own
/// card by a [`Link`]. Once that card leaves exile it is a new object (see CR 400.7), and it
/// is not one of them even when it is exiled again.
#[test]
fn cards_exiled_together_do_not_include_a_new_object_in_the_leaders_slot() {
    let (t, mut s, _) = bears(0);
    let (leader, under, other) = (exiled(&mut s, 0), exiled(&mut s, 1), exiled(&mut s, 2));
    let pile = Memo::LeftPileOf(Link::to(s.object_ref(leader)));
    s.remember(under, pile).unwrap();
    s.remember(other, pile).unwrap();
    let all: Bitboard<Slot> = [leader, under, other].into_iter().collect();
    assert_eq!(s.exiled_together(under), all);
    assert_eq!(s.exiled_together(leader), all);

    s.move_object(&mut Sink::off(), leader, Zone::Graveyard, Place::Top)
        .unwrap();
    s.move_object(&mut Sink::off(), leader, Zone::Exile, Place::Top)
        .unwrap();
    let rest: Bitboard<Slot> = [under, other].into_iter().collect();
    assert_eq!(s.exiled_together(under), rest);
    assert_eq!(s.exiled_together(leader), Bitboard::single(leader));
    derive(&t, &mut s);
    assert_eq!(s.check_stores(&t), Ok(()));
}

/// Cards under a token leader that went to a graveyard together stay linked after the token
/// ceases to exist (and `check_stores` accepts the link to `Zone::Nowhere`).
#[test]
fn cards_in_graveyard_under_a_token_leader_are_found_after_it_ceases_to_exist() {
    let (t, mut s, _) = bears(0);
    let token = s.library(Seat::P0)[0];
    let under = s.library(Seat::P0)[1];
    s.move_object(&mut Sink::off(), token, Zone::Graveyard, Place::Top)
        .unwrap();
    s.move_object(&mut Sink::off(), under, Zone::Graveyard, Place::Top)
        .unwrap();
    let became = s.object_ref(token);
    s.remember(under, Memo::LeftPileOf(Link::to(became)))
        .unwrap();
    s.cease_to_exist(token).unwrap();

    assert_eq!(
        s.pile_together_in(became, Zone::Graveyard),
        Bitboard::single(under)
    );
    assert_eq!(s.pile_together_in(became, Zone::Exile), Bitboard::EMPTY);
    derive(&t, &mut s);
    assert_eq!(s.check_stores(&t), Ok(()));
}

#[test]
fn a_status_the_layers_read_makes_them_stale_as_it_joins_or_leaves_a_marks_memo() {
    let (t, mut s, slots) = bears(1);
    s.mark(slots[0], ObjectMarks::SKIPS_NEXT_UNTAP).unwrap();
    derive(&t, &mut s);
    assert!(!s.flags.derived_dirty, "a status the layers ignore");

    s.mark(slots[0], ObjectMarks::RENOWNED).unwrap();
    assert!(
        s.flags.derived_dirty,
        "renowned joins the memo already there"
    );
    derive(&t, &mut s);

    s.unmark(slots[0], ObjectMarks::SKIPS_NEXT_UNTAP);
    assert!(!s.flags.derived_dirty);
    s.unmark(slots[0], ObjectMarks::RENOWNED);
    assert!(
        s.flags.derived_dirty,
        "renowned leaves and the memo ends empty"
    );
    assert_eq!(s.marks(slots[0]), ObjectMarks::NONE);
}

#[test]
fn new_memos_and_second_byte_kinds_survive_small_to_large_and_back() {
    let (t, mut small, slots) = bears(2);
    let paid = CastingKinds::NONE
        .with(CastingKind::Foretell)
        .with(CastingKind::Gift);
    small.remember(slots[0], Memo::Paid(paid)).unwrap();
    small.remember(slots[0], Memo::GiftTo(Seat::P1)).unwrap();
    let link = Link::to(small.object_ref(slots[1]));
    small.remember(slots[0], Memo::PairedWith(link)).unwrap();
    small.mark(slots[1], ObjectMarks::SKIPS_NEXT_UNTAP).unwrap();
    derive(&t, &mut small);

    let large: State<Large> = small.widen();
    let wide = |slot: Slot| slot.to::<LargeSlot>().unwrap();
    assert!(large.paid(wide(slots[0]), CastingKind::Gift));
    assert!(large.paid(wide(slots[0]), CastingKind::Foretell));
    assert!(!large.paid(wide(slots[0]), CastingKind::Bargain));
    assert_eq!(large.marks(wide(slots[1])), ObjectMarks::SKIPS_NEXT_UNTAP);
    assert_eq!(large.check_stores(&t), Ok(()));
    let back: State<Small> = large.relayout();
    assert_eq!(back, small);
    assert_eq!(back.memos.keys(), small.keyed);
}

/// A use of a lent ability names the object that lent it, whose slot has another number in each
/// layout. Tried for the first and last deck slot of each player and of the pool.
#[test]
fn a_lent_abilitys_use_is_remembered_from_small_to_large_and_back() {
    let (t, small, slots) = bears(1);
    let ability = ObjectAbility::own(2);
    let last = Slot::DECK_SLOTS - 1;
    for donor in [
        Slot::deck(Seat::P0, 0),
        Slot::deck(Seat::P0, last),
        Slot::deck(Seat::P1, 0),
        Slot::deck(Seat::P1, last),
        Slot::from_index(Slot::POOL),
        Slot::from_index(Slot::COUNT - 1),
    ] {
        let mut small = small;
        let key = AbilityKey::lent_by(donor, ability);
        small.mark_ability_used(slots[0], key).unwrap();
        small.mark_ability_used_once(slots[0], key).unwrap();
        derive(&t, &mut small);

        let large: State<Large> = small.widen();
        let user = slots[0].to::<LargeSlot>().unwrap();
        let wide = AbilityKey::lent_by(donor.to::<LargeSlot>().unwrap(), ability);
        assert!(large.ability_used_this_turn(user, wide), "{donor}");
        assert!(large.ability_used_once(user, wide), "{donor}");
        assert_eq!(large.try_relayout::<Small>(&t).as_ref(), Ok(&small));
    }
}

/// A use of an ability that came through other permanents is named by its donor and all of them,
/// and is not taken for a use of the same ability that came another way. Each slot changes its
/// number between layouts.
#[test]
fn a_use_of_an_ability_lent_on_names_the_whole_way() {
    let (t, mut small, slots) = bears(2);
    let ability = ObjectAbility::own(2);
    let last = Slot::from_index(Slot::COUNT - 1);
    let way = |steps: &[Slot]| {
        let mut name: Vec<AbilityKey> = steps.iter().map(|&s| AbilityKey::step(s)).collect();
        name.push(AbilityKey::end(ability));
        name
    };
    let short_chain = way(&[slots[1], last]);
    let long_chain = way(&[slots[1], slots[0], last]);
    for &key in short_chain.iter().chain(&long_chain) {
        let memo = Memo::AbilityUsedThisTurn(key);
        small.remember(slots[0], memo).unwrap();
    }
    derive(&t, &mut small);
    let holds = |name: &[AbilityKey]| small.memos_name_uses(slots[0], false, name) == 1;
    assert!(holds(&short_chain) && holds(&long_chain));
    assert_eq!(small.memos_name_uses(slots[0], true, &short_chain), 0);
    for other in [way(&[slots[1]]), way(&[last]), way(&[slots[0], last])] {
        assert!(!holds(&other), "{other:?}");
    }
    assert!(!holds(&[AbilityKey::lent_by(slots[1], ability)]));

    let large: State<Large> = small.widen();
    let wide = |slot: Slot| AbilityKey::step(slot.to::<LargeSlot>().unwrap());
    let name = [wide(slots[1]), wide(last), AbilityKey::end(ability)];
    let user = slots[0].to::<LargeSlot>().unwrap();
    assert_eq!(large.memos_name_uses(user, false, &name), 1);
    assert_eq!(large.try_relayout::<Small>(&t).as_ref(), Ok(&small));
}

/// A use that counts for one player alone is told apart from every other player's use of the
/// same ability and from a use that counts for the object, in both layouts.
#[test]
fn a_use_by_one_player_is_not_another_players() {
    let (t, mut small, slots) = bears(1);
    derive(&t, &mut small);
    let ability = ObjectAbility::own(2);
    let key = AbilityKey::of(ability).used_by(Seat::new(0));
    small.mark_ability_used(slots[0], key).unwrap();
    assert!(small.ability_used_this_turn(slots[0], key));
    assert!(!small.ability_used_this_turn(slots[0], AbilityKey::of(ability)));
    for other in 1..6 {
        let other = AbilityKey::of(ability).used_by(Seat::new(other));
        assert!(!small.ability_used_this_turn(slots[0], other));
    }
    // A card under a merged permanent has its own use, by its place in the pile.
    let merged = |place, seat| {
        let ability = ObjectAbility::Merged(place, vellum_card::AbilityIx::new(2));
        AbilityKey::of(ability).used_by(Seat::new(seat))
    };
    small.mark_ability_used(slots[0], merged(0, 1)).unwrap();
    for other in [merged(0, 0), merged(1, 1), merged(1, 0)] {
        assert!(!small.ability_used_this_turn(slots[0], other));
    }
    let large: State<Large> = small.widen();
    let user = slots[0].to::<LargeSlot>().unwrap();
    let wide = AbilityKey::of(ability).used_by(Seat::new(0));
    assert!(large.ability_used_this_turn(user, wide));
    assert_eq!(large.try_relayout::<Small>(&t).as_ref(), Ok(&small));
}

/// Two objects whose slots in [`Large`] are 256 apart lend two abilities, each with its own
/// limit. A donor in a slot that [`Small`] lacks keeps the game in [`Large`], even once the
/// donor has left it.
#[test]
fn a_lent_abilitys_use_names_the_whole_slot_of_its_donor() {
    let (t, mut small, slots) = bears(1);
    derive(&t, &mut small);
    let mut large: State<Large> = small.widen();
    let user = slots[0].to::<LargeSlot>().unwrap();
    let key = |donor| AbilityKey::lent_by(LargeSlot::from_index(donor), ObjectAbility::own(0));
    let far = LargeSlot::COUNT - 1;
    large.mark_ability_used_once(user, key(far)).unwrap();
    assert!(large.ability_used_once(user, key(far)));
    assert!(!large.ability_used_once(user, key(far - 256)));
    assert!(matches!(
        large.try_relayout::<Small>(&t),
        Err(Misfit::PoolTooSmall { .. })
    ));
}

/// A permanent that leaves while a "choose one that hasn't been chosen this turn" ability of it
/// waits keeps the modes chosen for that ability alone, as Silent Hallcreeper, whose own modes
/// include becoming a copy of another creature, may have become a copy of Genku, Future Shaper.
/// What the waiting triggers choose is added to them.
#[test]
fn a_departed_permanent_keeps_the_modes_of_its_waiting_ability() {
    let (t, mut s, slots) = bears(1);
    derive(&t, &mut s);
    let bear = s.permanent_at(slots[0]).unwrap();
    let ability = |index| crate::state::AbilityRef {
        source: Some(bear.into()),
        card: crate::ids::CardIx::default(),
        face: vellum_card::FaceIx::default(),
        ability: crate::state::TriggeredAbility::own(vellum_card::AbilityIx::new(index)),
        controller: Seat::P0.into(),
    };
    let pick = |mode| vellum_card::ModePicks::default().with(vellum_card::ModeIx::new(mode));
    let (waiting, other) = (ability(0), ability(1));
    s.remember_modes_chosen(&waiting, pick(1), true).unwrap();
    s.remember_modes_chosen(&waiting, pick(3), false).unwrap();
    s.remember_modes_chosen(&other, pick(2), true).unwrap();
    s.keep_modes_chosen(&t, bear, &waiting, true).unwrap();
    s.move_object(&mut Sink::off(), slots[0], Zone::Graveyard, Place::Top)
        .unwrap();
    assert_eq!(s.modes_chosen_before(&waiting, true), 0b010);
    s.remember_modes_chosen(&waiting, pick(0), true).unwrap();
    assert_eq!(s.modes_chosen_before(&waiting, true), 0b011);
}

/// A creature type noted for a permanent is its own alone, and is forgotten as it leaves. A type
/// no card of the game names can be noted again and again, since it stands for hundreds.
#[test]
fn a_noted_creature_type_belongs_to_one_permanent_until_it_leaves() {
    let (t, mut s, slots) = bears(2);
    derive(&t, &mut s);
    let info = crate::state::TriggerInfo::default();
    let (bear, other) = (s.object_ref(slots[0]), s.object_ref(slots[1]));
    s.note_creature_type(&t, bear, 3).unwrap();
    s.note_creature_type(&t, bear, 5).unwrap();
    s.note_creature_type(&t, bear, crate::chosen::ANOTHER)
        .unwrap();
    assert!(s.has_noted_type(bear, info, 3) && s.has_noted_type(bear, info, 5));
    assert!(!s.has_noted_type(bear, info, 4));
    assert!(!s.has_noted_type(bear, info, crate::chosen::ANOTHER));
    assert!(!s.has_noted_type(other, info, 3));
    s.note_creature_type(&t, bear, crate::chosen::ANOTHER)
        .unwrap();
    // Two of the four are types that no card of the game names, each a different one.
    assert_eq!(s.noted_type_count(slots[0]), 4);
    assert_eq!(s.noted_type_count(slots[1]), 0);
    s.move_object(&mut Sink::off(), slots[0], Zone::Graveyard, Place::Top)
        .unwrap();
    assert!(!s.has_noted_type(bear, info, 3));
    assert!(!s.has_noted_type(s.object_ref(slots[0]), info, 3));
}

/// Each player's own last turn decides what entered since it ended, and a permanent that no turn
/// has ended for is new to everyone. One that leaves and returns has not entered until it is noted
/// again (see CR 400.7).
#[test]
fn a_permanent_is_new_to_each_player_until_their_own_turn_ends() {
    let (_, mut s, slots) = bears(2);
    let since = |s: &State, slot| [Seat::P0, Seat::P1].map(|p| s.entered_since_turn_of(slot, p));
    assert_eq!(since(&s, slots[0]), [false; 2]);
    s.note_entered(slots[0]).unwrap();
    assert_eq!(since(&s, slots[0]), [true; 2]);
    s.note_turn_ended(PlayerSet::only(Seat::P0));
    s.note_entered(slots[1]).unwrap();
    assert_eq!(since(&s, slots[0]), [false, true]);
    assert_eq!(since(&s, slots[1]), [true; 2]);
    // An extra turn of the same player ends nothing for the other.
    s.note_turn_ended(PlayerSet::only(Seat::P0));
    assert_eq!(since(&s, slots[0]), [false, true]);
    s.note_turn_ended(PlayerSet::only(Seat::P1));
    assert_eq!(since(&s, slots[0]), [false; 2]);
    assert_eq!(since(&s, slots[1]), [false; 2]);
    s.note_entered(slots[1]).unwrap();
    s.move_object(&mut Sink::off(), slots[1], Zone::Graveyard, Place::Top)
        .unwrap();
    s.board().place(slots[1], Zone::Battlefield).unwrap();
    assert_eq!(since(&s, slots[1]), [false; 2]);
}

/// Each player's combats are remembered apart: another player's combat, or control of the creature
/// passing to them and back, ages nobody else's memory, and a combat without an attack is the last
/// one all the same.
#[test]
fn a_creature_remembers_whom_it_attacked_in_each_players_last_combat() {
    let (t, mut s, slots) = bears(1);
    let bear = slots[0];
    let turn_of = |s: &mut State, player| while s.begin_turn(&t).unwrap() != player {};
    let last = |s: &State| [Seat::P0, Seat::P1].map(|you| s.attacked_last_combat(bear, you));
    turn_of(&mut s, Seat::P0);
    s.begin_remembered_combat();
    s.remember_attack_on(bear, Seat::P1).unwrap();
    assert_eq!(last(&s), [None; 2]);
    turn_of(&mut s, Seat::P1);
    s.begin_remembered_combat();
    s.remember_attack_on(bear, Seat::P0).unwrap();
    s.begin_remembered_combat();
    assert_eq!(last(&s), [None, Some(Seat::P0)]);
    turn_of(&mut s, Seat::P0);
    s.begin_remembered_combat();
    assert_eq!(last(&s), [Some(Seat::P1), Some(Seat::P0)]);
    s.begin_remembered_combat();
    assert_eq!(last(&s), [None, Some(Seat::P0)]);
    s.move_object(&mut Sink::off(), bear, Zone::Graveyard, Place::Top)
        .unwrap();
    assert_eq!(last(&s), [None; 2]);
}
