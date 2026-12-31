//! The tests of effects on locked-in sets: what shares a place of the table, what frees one,
//! and when the table is full.

use super::*;

#[test]
fn one_effect_on_a_set_ends_with_its_duration_or_with_its_last_member() {
    let (t, mut s) = dealt();
    let [first, second] = [3, 70].map(Slot::from_index);
    let both = permanents(&mut s, &[3, 70]);
    let began = s.zones.next_timestamp;
    let start = |s: &mut State<Small>, members, duration| {
        s.start_effect_on_set(CardIx::FIRST, s.permanents_in(members), &[PUMPED], duration)
    };

    // One entry with one timestamp, whatever the number of members.
    assert_eq!(start(&mut s, both, Duration::Indefinite), Ok(()));
    assert_eq!(s.zones.next_timestamp, began + 1);
    let [effect] = *s.effects() else {
        panic!("one effect");
    };
    let Affects::Set(set) = effect.affected else {
        panic!("an effect on a set");
    };
    assert_eq!(effect.timestamp, began);
    assert_eq!((s.locked_in(set), s.keyed), (both, both));
    assert!(s.is_derived_stale());
    assert_eq!(s.check_stores(&t), Ok(()));

    // A member that leaves is no longer one, and is not again when its card comes back
    // (CR 400.7); the effect goes on for the other.
    s.board().place(first, Zone::Graveyard).unwrap();
    assert_eq!(s.locked_in(set), Bitboard::single(second));
    s.board().place(first, Zone::Battlefield).unwrap();
    assert_eq!(s.locked_in(set), Bitboard::single(second));
    assert_eq!(s.keyed, Bitboard::single(second));
    assert_eq!(s.layer_effects().count(), 1);
    assert_eq!(s.check_stores(&t), Ok(()));

    // No duration ends it. Its last member leaving does, and frees its place.
    s.expire(Duration::EndOfTurn);
    assert_eq!(s.effects().len(), 1);
    s.board().place(second, Zone::Hand).unwrap();
    assert_eq!(s.effects, Effects::empty());
    assert!(s.keyed.is_empty() && s.locked_in(set).is_empty());
    s.board().place(second, Zone::Battlefield).unwrap();

    // An effect that lasts until end of turn ends there, with every member still there.
    assert_eq!(start(&mut s, both, Duration::EndOfTurn), Ok(()));
    s.flags.derived_dirty = false;
    s.expire(Duration::EndOfTurn);
    assert_eq!(s.effects, Effects::empty());
    assert!(s.keyed.is_empty() && s.is_derived_stale());
    assert_eq!(s.check_stores(&t), Ok(()));
}

#[test]
fn an_effect_on_one_object_is_an_entry_on_it_and_one_on_none_never_begins() {
    let (t, mut s) = dealt();
    let one = permanents(&mut s, &[3]);
    let began = s.zones.next_timestamp;
    let nothing = Bitboard::EMPTY;
    assert_eq!(
        s.start_effect_on_set(
            CardIx::FIRST,
            s.permanents_in(nothing),
            &[PUMPED],
            Duration::EndOfTurn
        ),
        Ok(())
    );
    assert!(s.effects().is_empty());
    assert_eq!(s.zones.next_timestamp, began);

    assert_eq!(
        s.start_effect_on_set(
            CardIx::FIRST,
            s.permanents_in(one),
            &[PUMPED],
            Duration::EndOfTurn
        ),
        Ok(())
    );
    let third = s.object_ref(Slot::from_index(3));
    assert_eq!(s.effects()[0].affected, Affects::object(third));
    assert_eq!(s.effects()[0].timestamp, began);
    assert_eq!(s.effects.sets, Sets::empty());
    assert_eq!(s.check_stores(&t), Ok(()));
}

#[test]
fn a_set_survives_small_to_large_and_back() {
    let (t, mut small) = dealt();
    // The second player's cards keep their places, not their numbers.
    let members = permanents(&mut small, &[3, 70, 119]);
    let other = permanents(&mut small, &[4, 5]);
    for (members, duration) in [
        (members, Duration::Indefinite),
        (other, Duration::EndOfTurn),
    ] {
        small
            .start_effect_on_set(
                CardIx::FIRST,
                small.permanents_in(members),
                &[PUMPED],
                duration,
            )
            .unwrap();
    }
    let sets = |effects: &[ContinuousEffect<Large>]| {
        effects
            .iter()
            .map(|e| match e.affected {
                Affects::Set(set) => set,
                other => panic!("{other:?} is no set"),
            })
            .collect::<Vec<_>>()
    };

    let mut large: State<Large> = small.widen();
    let [first, second] = sets(large.effects())[..] else {
        panic!("two effects");
    };
    assert_eq!(large.locked_in(first), Bitboard::<LargeSlot>::from(members));
    assert_eq!(large.locked_in(second), Bitboard::<LargeSlot>::from(other));
    assert_eq!(large.check_stores(&t), Ok(()));
    let back: State<Small> = large.try_relayout(&t).unwrap();
    assert_eq!(back, small);

    // The wide game ends a member and an effect as the narrow one does.
    let seventieth = Slot::from_index(70).to::<LargeSlot>().unwrap();
    large.board().place(seventieth, Zone::Graveyard).unwrap();
    large.expire(Duration::EndOfTurn);
    small
        .board()
        .place(Slot::from_index(70), Zone::Graveyard)
        .unwrap();
    small.expire(Duration::EndOfTurn);
    assert_eq!(large.effects().len(), 1);
    assert_eq!(large.locked_in(first).count(), 2);
    assert_eq!(large.try_relayout::<Small>(&t).unwrap(), small);
}

/// Effects on the same permanents need one place of the table between them, so any number of them
/// fit in `Small`. One that ends leaves the others their set, and a permanent that leaves is
/// affected by none.
#[test]
fn effects_on_equal_sets_share_one_place() {
    let (t, mut s) = dealt();
    let members = permanents(&mut s, &[3, 5, 70]);
    let [first, second, third] = [3, 5, 70].map(Slot::from_index);
    let start = |s: &mut State<Small>, members, change, duration| {
        let members = s.permanents_in(members);
        s.start_effect_on_set(CardIx::FIRST, members, &[change, PUMPED], duration)
    };
    let shrunk = LayerChange::ModifyPt(-1, -1);
    for _ in 0..SETS {
        start(&mut s, members, shrunk, Duration::EndOfTurn).unwrap();
        start(&mut s, members, PUMPED, Duration::Indefinite).unwrap();
    }
    assert_eq!(s.effects().len(), 4 * SETS);
    assert_eq!(s.check_stores(&t), Ok(()));

    // Those of the turn end first, and each of the others is still on every member.
    s.expire(Duration::EndOfTurn);
    assert_eq!(s.effects().len(), 2 * SETS);
    for slot in [first, second, third] {
        assert_eq!(s.effects_on(slot).iter().count(), 2 * SETS);
    }
    assert_eq!(s.check_stores(&t), Ok(()));

    s.board().place(first, Zone::Graveyard).unwrap();
    assert_eq!(s.effects_on(first).iter().count(), 0);
    assert_eq!(s.effects_on(second).iter().count(), 2 * SETS);
    assert_eq!(s.check_stores(&t), Ok(()));

    // Another set takes a place of its own, and the last effect on one frees it.
    let two = permanents(&mut s, &[3, 5]);
    start(&mut s, two, shrunk, Duration::EndOfTurn).unwrap();
    assert_eq!(s.effects_on(third).iter().count(), 2 * SETS);
    assert_eq!(s.effects_on(first).iter().count(), 2);
    s.board().place(second, Zone::Hand).unwrap();
    s.board().place(third, Zone::Hand).unwrap();
    assert_eq!(s.effects().len(), 2);
    assert_eq!(s.effects_on(first).iter().count(), 2);
    assert_eq!(s.check_stores(&t), Ok(()));
    s.expire(Duration::EndOfTurn);
    assert_eq!(s.effects, Effects::empty());
}

/// An effect that finds the store full takes no place and frees none that another effect names.
#[test]
fn a_full_store_leaves_a_shared_set_to_its_effects() {
    let (t, mut s) = dealt();
    let members = permanents(&mut s, &[3, 70]);
    let start = |s: &mut State<Small>, members| {
        let members = s.permanents_in(members);
        s.start_effect_on_set(CardIx::FIRST, members, &[PUMPED], Duration::EndOfTurn)
    };
    for _ in 0..EFFECTS {
        start(&mut s, members).unwrap();
    }
    let others = permanents(&mut s, &[8, 9]);
    let began = s.effects;
    for refused in [members, others] {
        assert_eq!(start(&mut s, refused), Err(Full::here()));
        assert_eq!(s.effects, began);
    }
    let among = s.permanents_in(members);
    let rule = fixtures::table().rule_id(&FLASH).unwrap();
    let source = CardIx::FIRST;
    assert_eq!(
        s.start_rule_among(source, None, Seat::P1, rule, among, Duration::EndOfTurn),
        Err(Full::here())
    );
    assert_eq!(s.effects, began);
    assert_eq!(s.check_stores(&t), Ok(()));
}

#[test]
fn a_full_table_of_sets_returns_full_and_a_wide_one_grows() {
    let (t, mut small) = dealt();
    let pairs: Vec<Bitboard> = (0..=SETS)
        .map(|i| permanents(&mut small, &[2 * i, 2 * i + 1]))
        .collect();
    let mut large: State<Large> = small.widen();
    for &pair in &pairs[..SETS] {
        assert_eq!(
            small.start_effect_on_set(
                CardIx::FIRST,
                small.permanents_in(pair),
                &[PUMPED],
                Duration::EndOfTurn
            ),
            Ok(())
        );
    }
    let began = small.effects;
    assert_eq!(
        small.start_effect_on_set(
            CardIx::FIRST,
            small.permanents_in(pairs[SETS]),
            &[PUMPED],
            Duration::EndOfTurn
        ),
        Err(Full::here())
    );
    // What did not fit is in no index.
    assert_eq!(small.effects, began);
    assert!(!small.keyed.contains(Slot::from_index(2 * SETS)));
    assert_eq!(small.check_stores(&t), Ok(()));

    // A set whose effect ended leaves its place to the next.
    for member in [2, 3] {
        small
            .board()
            .place(Slot::from_index(member), Zone::Graveyard)
            .unwrap();
    }
    assert_eq!(small.effects().len(), SETS - 1);
    assert_eq!(
        small.start_effect_on_set(
            CardIx::FIRST,
            small.permanents_in(pairs[SETS]),
            &[PUMPED],
            Duration::EndOfTurn
        ),
        Ok(())
    );
    assert_eq!(small.check_stores(&t), Ok(()));

    for &pair in &pairs {
        let pair = Bitboard::<LargeSlot>::from(pair);
        assert_eq!(
            large.start_effect_on_set(
                LargeCardIx::FIRST,
                large.permanents_in(pair),
                &[PUMPED.relayout()],
                Duration::EndOfTurn
            ),
            Ok(())
        );
    }
    assert_eq!(large.effects().len(), SETS + 1);
    assert_eq!(
        large.fits::<Small>(&t),
        Err(Misfit::ListTooLong {
            list: "the locked-in sets",
            len: SETS + 1,
            capacity: SETS,
        })
    );
}
