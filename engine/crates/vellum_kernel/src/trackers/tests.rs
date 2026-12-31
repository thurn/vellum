//! The Trackers store's tests: which games keep a tracker or a count, what ends one, what it
//! tells apart and what it keeps across layouts.

use vellum_card::effect::build::{gain_life, if_then, permanents, sequence, you};
use vellum_card::{Ability, Amount, CardDef, Condition, Effect, Face, Filter, Objects, Types};

use super::*;
use crate::event::Sink;
use crate::format::Format;
use crate::layout::{Large, Table};
use crate::object::Derived;
use crate::profile::Profile;
use crate::rule_changes::Rules;
use crate::rule_changes::fixtures::LOYALTY;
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

/// A planeswalker with a loyalty ability that untaps the permanents that attacked this turn,
/// and a static ability that reads whether it entered this turn.
static WALKER: CardDef = CardDef {
    name: "Test Walker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        abilities: &[
            Ability::rule_change(&LOYALTY).only_if(&Condition::EnteredThisTurn(Objects::This)),
            Ability::loyalty(1).effect(&Effect::Untap(permanents(Filter::AttackedThisTurn))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "You gain life equal to the number of spells you cast this turn, then equal to the number
/// of cards you drew this turn. If you drew a card in your draw step this turn, you gain 1
/// life. If you attacked this turn, you gain 1 life. If you lost life this turn, you gain 1
/// life": every count read.
static TALLY: CardDef = CardDef {
    name: "Test Tally",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::SpellsCast(you()),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::CardsDrawn(you()),
            },
            if_then(Condition::DrewInDrawStep(you()), &gain_life(you(), 1)),
            if_then(Condition::AttackedThisTurn(you()), &gain_life(you(), 1)),
            if_then(Condition::LostLifeThisTurn(you()), &gain_life(you(), 1)),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&BEAR, &WALKER, &TALLY]);

/// A game of bears with `walkers` of the second player's cards a planeswalker, and two of
/// the first player's bears on the battlefield.
fn game(walkers: u8) -> (GameTable, State, [Slot; 2]) {
    let bears: &[(u8, &str)] = &[(40, "Test Bear")];
    let mixed = [(40 - walkers, "Test Bear"), (walkers, "Test Walker")];
    let t = GameTable::new(
        Format::CONSTRUCTED,
        &CARDS,
        [bears, if walkers == 0 { bears } else { &mixed }],
    )
    .unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    let slots = [s.library(Seat::P0)[0], s.library(Seat::P0)[1]];
    for slot in slots {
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
            power: L::Pt::from(what.power(t)),
            toughness: L::Pt::from(what.toughness(t)),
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
fn a_tracker_is_kept_only_in_a_game_with_a_card_that_reads_it() {
    // No card of the game reads either tracker: the rules' write is one AND, and nothing
    // is kept.
    let (t, mut s, [a, _]) = game(0);
    for tracker in Tracker::ALL {
        assert!(!t.can(tracker.capability()));
        s.track(&t, tracker, s.permanent_at(a).unwrap());
        assert!(!s.tracked(tracker, a));
    }
    assert_eq!(s.trackers, Trackers::empty());
    assert_eq!(s.check_stores(&t), Ok(()));
    // One arranged all the same breaks the store's invariant.
    s.board().set_tracked(a, Tracker::EnteredThisTurn, true);
    assert!(s.check_stores(&t).is_err());

    // One card that reads them, in either deck, and both are kept for every permanent.
    let (t, mut s, [a, b]) = game(1);
    for tracker in Tracker::ALL {
        assert!(t.can(tracker.capability()));
        s.track(&t, tracker, s.permanent_at(a).unwrap());
        assert!(s.tracked(tracker, a) && !s.tracked(tracker, b));
        assert!(Observation::new(&s, Seat::P1).tracked(tracker, a));
    }
    assert_eq!(s.check_stores(&t), Ok(()));
    // A tracker keys no slot: a tracked permanent leaves by the move's common path.
    assert!(s.keyed.is_empty());
}

#[test]
fn a_tracker_ends_with_the_turn_and_as_its_permanent_leaves() {
    let (t, mut s, [a, b]) = game(1);
    for slot in [a, b] {
        s.track(&t, Tracker::EnteredThisTurn, s.permanent_at(slot).unwrap());
        s.track(&t, Tracker::LoyaltyActivated, s.permanent_at(slot).unwrap());
        s.track(&t, Tracker::AttackedThisTurn, s.permanent_at(slot).unwrap());
    }
    // A checkpoint of the board would lose what the turn has noted.
    assert_eq!(
        s.stores_lingering(&t),
        Some("Test Bear entered this turn".to_owned())
    );

    // The object the card becomes is new (CR 400.7), back on the battlefield included:
    // nothing is tracked of it until the rules note it again. The other's stay.
    s.move_object(&mut Sink::off(), a, Zone::Graveyard, Place::Top)
        .unwrap();
    assert_eq!(s.trackers(a), Tracked::default());
    assert_eq!(s.check_stores(&t), Ok(()));
    s.move_object(&mut Sink::off(), a, Zone::Battlefield, Place::Top)
        .unwrap();
    assert_eq!(s.trackers(a), Tracked::default());
    s.track(&t, Tracker::EnteredThisTurn, s.permanent_at(a).unwrap());
    assert!(s.trackers(a).has(Tracker::EnteredThisTurn));
    assert!(!s.trackers(a).has(Tracker::LoyaltyActivated));
    assert!(!s.trackers(a).has(Tracker::AttackedThisTurn));
    assert!(Tracker::ALL.into_iter().all(|k| s.trackers(b).has(k)));

    // The next turn begins with nothing noted of it.
    s.begin_turn(&t).unwrap();
    assert_eq!(s.trackers, Trackers::empty());
    assert_eq!(s.stores_lingering(&t), None);
}

#[test]
fn phasing_preserves_a_permanents_turn_trackers() {
    let (t, mut s, [a, _]) = game(1);
    s.track(&t, Tracker::EnteredThisTurn, s.permanent_at(a).unwrap());
    s.track(&t, Tracker::LoyaltyActivated, s.permanent_at(a).unwrap());
    let tracked = s.trackers(a);
    let slots = Bitboard::single(a);
    derive(&t, &mut s);

    s.phase_out(&t, s.permanents_in(slots)).unwrap();
    derive(&t, &mut s);
    assert_eq!(s.trackers(a), tracked);
    assert_eq!(s.check_invariants(&t), Ok(()));

    s.phase_in(s.phasing_in_for(s.object(a).owner().unwrap()))
        .unwrap();
    derive(&t, &mut s);
    assert_eq!(s.trackers(a), tracked);
    assert_eq!(s.check_invariants(&t), Ok(()));
}

#[test]
fn signature_tells_two_permanents_apart_by_a_tracker() {
    let (t, mut s, [a, b]) = game(1);
    let same = |t: &GameTable, s: &mut State| {
        derive(t, s);
        s.signature(a) == s.signature(b)
    };
    assert!(same(&t, &mut s));
    // Nothing else about a permanent says a loyalty ability of it was activated.
    s.track(&t, Tracker::LoyaltyActivated, s.permanent_at(a).unwrap());
    assert_eq!(s.object(a).flags(), s.object(b).flags());
    assert!(!same(&t, &mut s));
    s.track(&t, Tracker::LoyaltyActivated, s.permanent_at(b).unwrap());
    assert!(same(&t, &mut s));
    s.track(&t, Tracker::EnteredThisTurn, s.permanent_at(b).unwrap());
    assert!(!same(&t, &mut s));
}

#[test]
fn trackers_survive_small_to_large_and_back() {
    let (t, mut small, [a, b]) = game(1);
    small.track(&t, Tracker::EnteredThisTurn, small.permanent_at(a).unwrap());
    small.track(
        &t,
        Tracker::LoyaltyActivated,
        small.permanent_at(b).unwrap(),
    );
    derive(&t, &mut small);

    let large: State<Large> = small.widen();
    let wide = |slot: Slot| slot.to::<LargeSlot>().unwrap();
    assert!(large.tracked(Tracker::EnteredThisTurn, wide(a)));
    assert!(!large.tracked(Tracker::LoyaltyActivated, wide(a)));
    assert!(large.tracked(Tracker::LoyaltyActivated, wide(b)));
    assert_eq!(large.check_stores(&t), Ok(()));
    assert_eq!(large.fits::<Small>(&t), Ok(()));
    let back: State<Small> = large.relayout();
    assert_eq!(back, small);
}

/// A game of bears, with a Test Tally in the second player's deck if `reads`.
fn counting(reads: bool) -> (GameTable, State) {
    let bears: &[(u8, &str)] = &[(40, "Test Bear")];
    let mixed: &[(u8, &str)] = &[(39, "Test Bear"), (1, "Test Tally")];
    let t = GameTable::new(
        Format::CONSTRUCTED,
        &CARDS,
        [bears, if reads { mixed } else { bears }],
    )
    .unwrap();
    let s = State::new(&t, 7, Profile::EXACT).unwrap();
    (t, s)
}

/// The five counts a capability keeps, which Test Tally reads.
const FIRST_FIVE: [Count; 5] = [
    Count::SpellsCast,
    Count::CardsDrawn,
    Count::DrewInDrawStep,
    Count::AttackersDeclared,
    Count::LifeLost,
];

#[test]
fn a_count_is_kept_only_in_a_game_with_a_card_that_reads_it() {
    // No card of the game reads a count: the table gives none a place, and nothing is kept.
    let (t, mut s) = counting(false);
    let active = s.turn().active();
    for count in Count::ALL {
        assert_eq!(t.tally_place(count, Span::ThisTurn), None);
        s.count(&t, count, active).unwrap();
        assert_eq!(s.counted(&t, count, Span::ThisTurn, active), 0);
    }
    assert_eq!(s.trackers, Trackers::empty());
    assert_eq!(s.check_stores(&t), Ok(()));
    // One arranged all the same breaks the store's invariant.
    s.board().set_counted(&t, active, Count::SpellsCast, 1);
    assert!(s.check_stores(&t).is_err());

    // A card that reads them, in either deck, and each is kept for each player, at the place
    // of its own index.
    let (t, mut s) = counting(true);
    let other = s.next_player(active);
    for count in FIRST_FIVE {
        assert!(t.can(count.capability().unwrap()));
        assert_eq!(
            t.tally_place(count, Span::ThisTurn),
            u8::try_from(count.index()).ok()
        );
        s.count(&t, count, active).unwrap();
        s.count(&t, count, active).unwrap();
        assert_eq!(s.counted(&t, count, Span::ThisTurn, active), 2);
        assert_eq!(s.counted(&t, count, Span::ThisTurn, other), 0);
        assert_eq!(
            Observation::new(&s, other).counted(&t, count, Span::ThisTurn, active),
            2
        );
    }
    // The counts no capability names are kept only where a card reads them.
    for count in &Count::ALL[5..] {
        assert_eq!(count.capability(), None);
        assert_eq!(t.tally_place(*count, Span::ThisTurn), None);
        s.count(&t, *count, active).unwrap();
        assert_eq!(s.counted(&t, *count, Span::ThisTurn, active), 0);
    }
    s.count(&t, Count::SpellsCast, other).unwrap();
    assert_eq!(s.counted(&t, Count::SpellsCast, Span::ThisTurn, other), 1);
    assert_eq!(s.check_stores(&t), Ok(()));
    // A player draws in their own draw step only, on their own turn (CR 504.1).
    s.board().set_counted(&t, other, Count::DrewInDrawStep, 1);
    assert!(s.check_stores(&t).is_err());
}

#[test]
fn a_count_ends_with_the_turn_and_survives_small_to_large_and_back() {
    let (t, mut s) = counting(true);
    let active = s.turn().active();
    s.count(&t, Count::CardsDrawn, active).unwrap();
    s.count(&t, Count::SpellsCast, s.next_player(active))
        .unwrap();
    // A checkpoint of the board would lose what the turn has counted.
    assert!(s.stores_lingering(&t).is_some());

    let large: State<Large> = s.widen();
    for count in Count::ALL {
        for player in s.players().in_seat_order() {
            assert_eq!(
                large.counted(&t, count, Span::ThisTurn, player),
                u64::from(s.counted(&t, count, Span::ThisTurn, player))
            );
        }
    }
    assert_eq!(large.check_stores(&t), Ok(()));
    let back: State<Small> = large.relayout();
    assert_eq!(back, s);

    // The next turn begins with nothing counted.
    s.begin_turn(&t).unwrap();
    assert_eq!(s.trackers, Trackers::empty());
    assert_eq!(s.stores_lingering(&t), None);
}

/// A count no card of the game reads stays zero, and a zero count after the first three adds
/// nothing to the store's hash: an empty store hashes as its first two sets alone, as it did
/// before the later counts were added, so a saved game's hashes still hold.
#[test]
fn a_later_count_at_zero_leaves_the_hash_as_it_was() {
    let (t, mut s) = counting(true);
    let active = s.turn().active();
    assert_eq!(hash(&s.trackers), hash(&&s.trackers.sets[..2]));
    s.count_by(&t, Count::LifeLost, active, 3).unwrap();
    assert_eq!(s.counted(&t, Count::LifeLost, Span::ThisTurn, active), 3);
    assert_ne!(hash(&s.trackers), hash(&&s.trackers.sets[..2]));
}

fn hash(value: &impl std::hash::Hash) -> u64 {
    use std::hash::{DefaultHasher, Hasher as _};
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

/// What the store's hash fed before its counts were kept at places, when each player had an
/// array of the five first counts: the saved games' and the pinned corpus's hashes.
fn hash_of_five(trackers: &Trackers, counts: [[u8; 5]; 2]) -> u64 {
    use std::hash::{DefaultHasher, Hash as _, Hasher as _};
    let mut h = DefaultHasher::new();
    trackers.sets[..2].hash(&mut h);
    if counts.iter().flat_map(|c| &c[..3]).any(|&n| n > 0) {
        counts.len().hash(&mut h);
        for c in counts {
            [c[0], c[1], c[2]].hash(&mut h);
        }
    }
    for count in &FIRST_FIVE[3..] {
        if counts.iter().any(|c| c[count.index()] > 0) {
            count.hash(&mut h);
            for c in counts {
                c[count.index()].hash(&mut h);
            }
        }
    }
    h.finish()
}

#[test]
fn the_five_first_counts_hash_as_they_did() {
    let (t, mut s) = counting(true);
    let active = s.turn().active();
    let other = s.next_player(active);
    for (count, by, player) in [
        (Count::SpellsCast, 2, active),
        (Count::DrewInDrawStep, 1, active),
        (Count::AttackersDeclared, 3, active),
        (Count::LifeLost, 7, other),
    ] {
        s.count_by(&t, count, player, by).unwrap();
    }
    let mut counts = [[0u8; 5]; 2];
    for player in [active, other] {
        for count in FIRST_FIVE {
            counts[player.index()][count.index()] = s.counted(&t, count, Span::ThisTurn, player);
        }
    }
    assert_eq!(hash(&s.trackers), hash_of_five(&s.trackers, counts));
}

#[test]
fn a_count_read_after_the_first_five_takes_the_lowest_place_left() {
    let (mut t, _) = counting(false);
    t.read_tallies(&[(Count::Crimes, Span::ThisTurn)]);
    assert_eq!(t.tally_place(Count::Crimes, Span::ThisTurn), Some(0));
    let (mut t, _) = counting(true);
    t.read_tallies(&[(Count::Descended, Span::ThisTurn)]);
    assert_eq!(t.tally_place(Count::Descended, Span::ThisTurn), Some(5));
    // Reading one of last turn reads it of this turn too.
    t.read_tallies(&[(Count::SpellsCast, Span::LastTurn)]);
    assert_eq!(t.tally_place(Count::SpellsCast, Span::LastTurn), Some(6));
    assert_eq!(t.last_turn_pairs(), &[(0, 6)]);
    t.read_tallies(&[(Count::LifeGained, Span::LastTurn)]);
    assert_eq!(t.last_turn_pairs(), &[(0, 6), (7, 8)]);
}

/// A sixth place has no room in `Small`: the write is `Full`, and the game goes on in `Large`,
/// which keeps it and refuses to go back while it holds a count.
#[test]
fn a_sixth_place_is_full_in_small_and_kept_in_large() {
    let (mut t, mut s) = counting(true);
    t.read_tallies(&[(Count::LifeGained, Span::ThisTurn)]);
    let active = s.turn().active();
    s.count(&t, Count::SpellsCast, active).unwrap();
    let before = s;
    assert!(s.count_by(&t, Count::LifeGained, active, 2).is_err());
    assert_eq!(s, before);

    let mut large: State<Large> = s.widen();
    large.count_by(&t, Count::LifeGained, active, 2).unwrap();
    assert_eq!(
        large.counted(&t, Count::LifeGained, Span::ThisTurn, active),
        2
    );
    assert_eq!(
        large.counted(&t, Count::SpellsCast, Span::ThisTurn, active),
        1
    );
    assert_eq!(large.check_stores(&t), Ok(()));
    assert!(large.fits::<Small>(&t).is_err());
    // Its places are copied by index, there and back.
    let wide: State<Large> = large.relayout();
    assert_eq!(wide, large);
}

#[test]
fn a_count_of_last_turn_is_this_turns_as_it_ended_and_then_forgotten() {
    let (mut t, mut s) = counting(false);
    t.read_tallies(&[(Count::LifeGained, Span::LastTurn)]);
    let active = s.turn().active();
    s.count_by(&t, Count::LifeGained, active, 3).unwrap();
    assert_eq!(s.check_stores(&t), Ok(()));
    s.begin_turn(&t).unwrap();
    assert_eq!(s.counted(&t, Count::LifeGained, Span::ThisTurn, active), 0);
    assert_eq!(s.counted(&t, Count::LifeGained, Span::LastTurn, active), 3);
    assert_eq!(s.check_stores(&t), Ok(()));
    // The board would lose it at a checkpoint.
    assert!(s.stores_lingering(&t).is_some());
    s.begin_turn(&t).unwrap();
    assert_eq!(s.counted(&t, Count::LifeGained, Span::LastTurn, active), 0);
    assert_eq!(s.trackers, Trackers::empty());
}

/// Combat damage dealt to a player is kept through the other players' turns until a turn of their
/// own ends.
#[test]
fn a_count_since_your_own_turn_lasts_until_that_turn_ends() {
    let (mut t, _) = counting(false);
    t.read_tallies(&[(Count::CombatDamageSinceOwnTurn, Span::ThisTurn)]);
    let place = usize::from(
        t.tally_place(Count::CombatDamageSinceOwnTurn, Span::ThisTurn)
            .expect("kept"),
    );
    let mut trackers = Trackers::<Small>::empty();
    trackers.set_place(place, Seat::P0, 2);
    let theirs = trackers.next_turn(&t, PlayerSet::only(Seat::P1)).unwrap();
    assert_eq!(theirs.counts[0].as_ref()[place], 2);
    let own = theirs.next_turn(&t, PlayerSet::only(Seat::P0)).unwrap();
    assert_eq!(own.counts[0].as_ref()[place], 0);
}

/// What a player did in their own turn is kept through the others' turns, and their next turn
/// replaces it, with nothing if they do nothing then.
#[test]
fn what_a_player_did_last_turn_is_kept_until_their_next_turn_ends() {
    for (count, own_turn) in Count::OWN_TURN {
        let (mut t, _) = counting(false);
        let counts = [count, own_turn];
        t.read_tallies(&counts.map(|count| (count, Span::ThisTurn)));
        let [turn, kept] =
            counts.map(|count| usize::from(t.tally_place(count, Span::ThisTurn).expect("kept")));
        let mut trackers = Trackers::<Small>::empty();
        trackers.set_place(turn, Seat::P1, 1);
        let after = |trackers: &Trackers<Small>| {
            let counts = trackers.counts[1].as_ref();
            (counts[turn], counts[kept])
        };
        let acted = trackers.next_turn(&t, PlayerSet::only(Seat::P1)).unwrap();
        assert_eq!(after(&acted), (0, 1), "{count:?}");
        let others = acted.next_turn(&t, PlayerSet::only(Seat::P0)).unwrap();
        assert_eq!(after(&others), (0, 1), "{count:?}");
        let idle = others.next_turn(&t, PlayerSet::only(Seat::P1)).unwrap();
        assert_eq!(after(&idle), (0, 0), "{count:?}");
    }
}

#[test]
fn the_turn_clears_turn_flags_and_colors_cast_but_keeps_game_spells_cast() {
    let (t, _) = counting(false);
    let mut trackers = Trackers::<Small>::empty();
    trackers.turn_flags[0] = TurnFlag::LeftBattlefield.bit() | TurnFlag::LifeGained.bit();
    trackers.game_spells_cast[1] = 1;
    trackers.colors_cast[0] = vellum_card::Colors::BLUE;
    let trackers = trackers.next_turn(&t, PlayerSet::only(Seat::P0)).unwrap();
    assert_eq!(trackers.turn_flags, [0, 0]);
    assert_eq!(trackers.colors_cast, [vellum_card::Colors::NONE; 2]);
    assert_eq!(trackers.game_spells_cast, [0, 1]);
    let large: Trackers<Large> = trackers.relayout();
    assert_eq!(large.game_spells_cast[..2], [0, 1]);
}

/// [`Small`] keeps the cycles of two cards that ask, up to the most a card can ask for, and a third
/// card's fit only [`Large`], from which there is then no way back.
#[test]
fn the_cycles_of_a_third_card_need_large() {
    let (mut t, mut s) = counting(false);
    t.ask_cycles(&[0, 1, 2]);
    let card = crate::CardIx::new;
    for _ in 0..20 {
        s.note_cycled(&t, Seat::P0, card(1)).unwrap();
    }
    s.note_cycled(&t, Seat::P0, card(0)).unwrap();
    s.note_cycled(&t, Seat::P0, card(7)).unwrap();
    assert!(s.note_cycled(&t, Seat::P0, card(2)).is_err());
    let times = |s: &State, player| [0, 1, 2].map(|at| s.times_cycled(&t, player, card(at)));
    assert_eq!(times(&s, Seat::P0), [1, Condition::CYCLES_COUNTED, 0]);
    assert_eq!(times(&s, Seat::P1), [0, 0, 0]);

    let mut large: Trackers<Large> = s.trackers.relayout();
    assert_eq!(large.fits::<Small>(), Ok(()));
    large.game_names[0] += 1 << 8;
    assert!(large.fits::<Small>().is_err());
}

/// The names of the creatures that dealt combat damage share that number too, a bit each above the
/// cycles and the casts, and a name noted twice is noted once.
#[test]
fn combat_victims_share_the_number_of_cycles_and_casts() {
    let (mut t, mut s) = counting(false);
    t.ask_cycles(&[0]);
    t.ask_named_casts(&[1]);
    t.ask_combat_victims(&["Asked First", "Asked Second"]);
    let card = crate::CardIx::new;
    for _ in 0..2 {
        s.add_combat_victim(&t, Seat::P1, 1).unwrap();
    }
    s.add_named_cast(&t, Seat::P1, 0).unwrap();
    let hit = |player| {
        ["Asked First", "Asked Second", "Never Asked"].map(|name| s.combat_victim(&t, player, name))
    };
    assert_eq!(hit(Seat::P1), [false, true, false]);
    assert_eq!(hit(Seat::P0), [false; 3]);
    assert_eq!(s.named_casts(&t, Seat::P1, card(1)), 1);
    assert_eq!(s.times_cycled(&t, Seat::P1, card(0)), 0);
}

/// The casts by name share a player's number with the cycles, each card at bits of its own, and
/// stop at the most a card can tell apart.
#[test]
fn casts_by_name_and_cycles_do_not_mix() {
    let (mut t, mut s) = counting(false);
    t.ask_cycles(&[0]);
    t.ask_named_casts(&[0, 1, 2]);
    let card = crate::CardIx::new;
    s.note_cycled(&t, Seat::P0, card(0)).unwrap();
    for _ in 0..5 {
        s.add_named_cast(&t, Seat::P0, 1).unwrap();
    }
    s.add_named_cast(&t, Seat::P1, 0).unwrap();
    // The third card's count has no room in `Small`.
    assert!(s.add_named_cast(&t, Seat::P0, 2).is_err());
    assert_eq!(s.times_cycled(&t, Seat::P0, card(0)), 1);
    assert_eq!(s.times_cycled(&t, Seat::P1, card(0)), 0);
    let casts = |player| [0, 1, 2, 7].map(|at| s.named_casts(&t, player, card(at)));
    assert_eq!(casts(Seat::P0), [0, 3, 0, 0]);
    assert_eq!(casts(Seat::P1), [1, 0, 0, 0]);
}
