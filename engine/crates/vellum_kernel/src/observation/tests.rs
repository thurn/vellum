//! Determinization of a shared-deck game: one pool dealt across the shared library and the
//! opponent's hand, keeping every card the viewer knows and the deck list's multiset.

use crate::format::fixtures::SHARED_ZONES_FORMAT;
use vellum_card::{CardDef, Seat, Zone};

use crate::bitboard::Bitboard;
use crate::event::Sink;
use crate::format::Format;
use crate::ids::{CardId, SlotId};
use crate::layout::{Large, Layout, Small};
use crate::observation::Observation;
use crate::profile::Profile;
use crate::rng::SplitMix64;
use crate::state::{State, ZoneKey};
use crate::table::{CardTable, GameTable};
use crate::zone::Place;

static ALPHA: CardDef = CardDef {
    name: "Alpha",
    shape: vellum_card::definition::Shape::Single,
    faces: &[],
    tokens: &[],
};
static BETA: CardDef = CardDef {
    name: "Beta",
    shape: vellum_card::definition::Shape::Single,
    faces: &[],
    tokens: &[],
};
static GAMMA: CardDef = CardDef {
    name: "Gamma",
    shape: vellum_card::definition::Shape::Single,
    faces: &[],
    tokens: &[],
};
static DELTA: CardDef = CardDef {
    name: "Delta",
    shape: vellum_card::definition::Shape::Single,
    faces: &[],
    tokens: &[],
};
static CARDS: CardTable = CardTable::new(&[&ALPHA, &BETA, &GAMMA, &DELTA]);

const COUNTS: [u8; 4] = [30, 25, 15, 10];

fn shared_table() -> GameTable {
    GameTable::new(
        SHARED_ZONES_FORMAT,
        &CARDS,
        [
            &[
                (COUNTS[0], "Alpha"),
                (COUNTS[1], "Beta"),
                (COUNTS[2], "Gamma"),
                (COUNTS[3], "Delta"),
            ],
            &[],
        ],
    )
    .unwrap()
}

fn multiset<L: Layout>(s: &State<L>, t: &GameTable) -> [u8; 4] {
    let mut counts = [0u8; 4];
    for i in 0..t.deck_len(Seat::P0) {
        let slot = L::Slot::shared_deck(i);
        counts[s.object(slot).card.index()] += 1;
    }
    counts
}

fn check_thousand_determinizations<L: Layout>() {
    let t = shared_table();
    let mut s = State::<L>::deal(&t, 7, Profile::EXACT).unwrap();
    let sink = &mut Sink::off();

    // Both players draw opening cards.
    let mut p0_hand = Vec::new();
    let mut p1_hand = Vec::new();
    for _ in 0..5 {
        p0_hand.push(s.draw(sink, Seat::P0).unwrap().unwrap());
        p1_hand.push(s.draw(sink, Seat::P1).unwrap().unwrap());
    }

    // P0 looks at the top of the shared library and watches P1 draw it.
    let watched_draw = s.library_from_top(Seat::P0).next().unwrap();
    s.look(sink, Seat::P0, Bitboard::single(watched_draw));
    assert_eq!(s.draw(sink, Seat::P1).unwrap(), Some(watched_draw));
    assert!(s.knows(Seat::P0, watched_draw) && s.knows(Seat::P1, watched_draw));

    // P0 puts a known card back on top of the shared library.
    let known_top = p0_hand.pop().unwrap();
    s.move_object(sink, known_top, Zone::Library, Place::Top)
        .unwrap();
    assert!(s.knows(Seat::P0, known_top) && !s.knows(Seat::P1, known_top));

    // Move cards to public zones (shared graveyard and exile).
    let to_grave = p0_hand.pop().unwrap();
    s.move_object(sink, to_grave, Zone::Graveyard, Place::Top)
        .unwrap();
    let to_exile = p1_hand.pop().unwrap();
    s.move_object(sink, to_exile, Zone::Exile, Place::Top)
        .unwrap();
    assert_eq!(s.check_invariants(&t), Ok(()));

    let mut rng = SplitMix64::new(42);
    for viewer in [Seat::P0, Seat::P1] {
        let obs = Observation::new(&s, viewer);
        let mut hand_changed = false;
        let mut lib_changed = false;
        let opponent = if viewer == Seat::P0 {
            Seat::P1
        } else {
            Seat::P0
        };
        let opp_hand = s.zone(ZoneKey::Of(opponent, Zone::Hand));
        let library = s.zone(ZoneKey::Of(Seat::P0, Zone::Library));

        for _ in 0..1_000 {
            let det = obs.determinize(&t, &mut rng);
            assert_eq!(det.check_invariants(&t), Ok(()));
            assert_eq!(multiset(&det, &t), COUNTS);

            for i in 0..t.deck_len(Seat::P0) {
                let slot = L::Slot::shared_deck(i);
                if s.knows(viewer, slot) {
                    assert_eq!(det.object(slot).card, s.object(slot).card);
                } else if det.object(slot).card != s.object(slot).card {
                    if opp_hand.contains(slot) {
                        hand_changed = true;
                    }
                    if library.contains(slot) {
                        lib_changed = true;
                    }
                }
            }
            if viewer == Seat::P0 {
                assert_eq!(det.object(known_top).card, s.object(known_top).card);
                assert_eq!(det.object(watched_draw).card, s.object(watched_draw).card);
            }
        }
        assert!(hand_changed, "opponent hand never varied for {viewer:?}");
        assert!(lib_changed, "shared library never varied for {viewer:?}");

        // `determinize_libraries` keeps every hand fixed and redeals unknown library cards.
        let mut lib_only_changed = false;
        for _ in 0..20 {
            let det = obs.determinize_libraries(&t, &mut rng);
            assert_eq!(det.check_invariants(&t), Ok(()));
            assert_eq!(multiset(&det, &t), COUNTS);
            for p in [Seat::P0, Seat::P1] {
                for slot in s.zone(ZoneKey::Of(p, Zone::Hand)).iter() {
                    assert_eq!(det.object(slot).card, s.object(slot).card);
                }
            }
            if viewer == Seat::P0 {
                assert_eq!(det.object(known_top).card, s.object(known_top).card);
            }
            lib_only_changed |= library
                .iter()
                .any(|slot| !s.knows(viewer, slot) && det.object(slot).card != s.object(slot).card);
        }
        assert!(lib_only_changed);
    }
}

#[test]
fn a_thousand_determinizations_of_a_shared_position_keep_multiset_and_known_cards() {
    check_thousand_determinizations::<Small>();
    check_thousand_determinizations::<Large>();
}

#[test]
fn a_shared_subgame_determinizes_from_the_shared_deck() {
    let t = shared_table();
    let mut outer = State::<Large>::deal(&t, 11, Profile::EXACT).unwrap();
    let sink = &mut Sink::off();
    for _ in 0..4 {
        outer.draw(sink, Seat::P0).unwrap();
        outer.draw(sink, Seat::P1).unwrap();
    }
    let mut inner = outer.deal_subgame(SHARED_ZONES_FORMAT).unwrap();
    let p0_sub = inner.draw(sink, Seat::P0).unwrap().unwrap();
    let p1_sub = inner.draw(sink, Seat::P1).unwrap().unwrap();
    outer.enter_subgame(inner).unwrap();
    let inner = outer;

    let mut rng = SplitMix64::new(99);
    for viewer in [Seat::P0, Seat::P1] {
        let det = Observation::new(&inner, viewer).determinize(&t, &mut rng);
        let outer_det = det.suspended_game().expect("suspended shared game");
        assert_eq!(outer_det.check_invariants(&t), Ok(()));
        assert_eq!(multiset(outer_det, &t), COUNTS);
        for slot in [p0_sub, p1_sub] {
            if inner.knows(viewer, slot) {
                assert_eq!(det.object(slot).card, inner.object(slot).card);
            }
        }
        // Every card in the subgame comes from the outer game's shared library multiset.
        let mut inner_counts = [0usize; 4];
        let mut outer_lib_counts = [0usize; 4];
        for i in 0..t.deck_len(Seat::P0) {
            let slot = crate::ids::LargeSlot::shared_deck(i);
            if det.object(slot).zone != Zone::Nowhere {
                inner_counts[det.object(slot).card.index()] += 1;
            }
            if outer_det.object(slot).zone == Zone::Library {
                outer_lib_counts[outer_det.object(slot).card.index()] += 1;
            }
        }
        assert_eq!(inner_counts, outer_lib_counts);
    }
}

#[test]
fn modal_hidden_pick_finds_mode_filter() {
    use crate::decision::{Candidates, Decision, DecisionKind};
    use crate::fixed::Fixed;
    use crate::ids::{CardIx, Slot};
    use crate::pending::hidden_pick_answer;
    use crate::stack::{StackEntry, StackItem};
    use vellum_card::prelude::{
        Ability, Face, Filter, Modal, Mode, ModeCount, Objects, Players, Prompt, Purpose, Types,
        may_choose_hidden,
    };

    static HIDDEN_PICK: vellum_card::Effect = may_choose_hidden(
        Players::You,
        Objects::InZoneOf {
            zone: Zone::Hand,
            players: &Players::You,
            filter: Filter::Types(Types::CREATURE),
        },
        Prompt::new(Purpose::Look).most(1),
    );
    static MODAL: Modal = Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        shared: None,
        modes: &[
            Mode::new(&vellum_card::Effect::Sequence(&[]), &[]),
            Mode::new(&HIDDEN_PICK, &[]),
        ],
        spree: false,
        escalate: vellum_card::ManaCost::NONE,
    };
    static MODAL_FACES: [Face; 1] = [Face::EMPTY
        .types(Types::SORCERY)
        .abilities(&[Ability::modal(&MODAL)])];
    static MODAL_CARD: CardDef = CardDef {
        name: "Modal Hidden Pick",
        shape: vellum_card::definition::Shape::Single,
        faces: &MODAL_FACES,
        tokens: &[],
    };
    static MODAL_CARDS: CardTable = CardTable::new(&[&MODAL_CARD]);

    let t = GameTable::new(
        Format::CONSTRUCTED,
        &MODAL_CARDS,
        [&[(40, "Modal Hidden Pick")], &[(40, "Modal Hidden Pick")]],
    )
    .unwrap();
    let mut s = State::<Small>::deal(&t, 3, Profile::EXACT).unwrap();
    let picked = Slot::from_index(1);
    let spell_slot = Slot::from_index(0);
    let question = Decision {
        player: Seat::P0,
        decider: Seat::P0,
        kind: DecisionKind::Priority,
        candidates: Candidates::Objects(Bitboard::EMPTY),
        prompt: Prompt::new(Purpose::ALL[0]),
        about: Bitboard::EMPTY,
        filter: None,
    };
    let mut sink = Sink::off();
    s.board().place(spell_slot, Zone::Stack).unwrap();
    let entry = StackEntry::<Small>::new(StackItem::Spell {
        object: s.object_ref(spell_slot),
        controller: Seat::P0,
        card: CardIx::FIRST,
        face: vellum_card::FaceIx::FRONT,
        costs: vellum_card::Castings::NONE,
        paid: None,
    });
    s.put_on_stack(&mut sink, entry).unwrap();
    s.pause_resolution(Fixed::default(), 0, &0, question, true);
    s.record_answer(hidden_pick_answer::<Small>(Some(picked)))
        .unwrap();

    let picks = Observation::new(&s, Seat::P1)
        .unseen_hidden_picks(&t)
        .expect("modal hidden pick should be found from ability.modes()");
    assert!(picks.slots.contains(picked));
    assert_eq!(picks.filter, Filter::Types(Types::CREATURE));
}

/// A card picked from a hand to pay a cost or for a keyword is a hidden pick, so an observer
/// deals that slot a card it could have been.
#[test]
fn payments_and_keywords_name_their_hidden_picks_filter() {
    use vellum_card::prelude::{
        Cost, CostPart, Effect, Filter, KeywordEffect, Objects, Players, Types, each_may_pay,
    };

    static DISCARD_A_CREATURE: [CostPart; 1] = [CostPart::discard(Filter::Types(Types::CREATURE))];
    static NOTHING: Effect = Effect::Sequence(&[]);
    static EACH: Effect = each_may_pay(
        Players::EachPlayer,
        Cost::of_parts(&DISCARD_A_CREATURE),
        &NOTHING,
    );
    static SWAP: Effect = Effect::Keyword(&KeywordEffect::AuraSwap);
    let filter = |effect: &Effect| match effect.hidden_pick() {
        Some(Objects::InZoneOf { filter, .. }) => Some(filter),
        _ => None,
    };
    assert_eq!(filter(&EACH), Some(Filter::Types(Types::CREATURE)));
    assert_eq!(filter(&SWAP), Some(KeywordEffect::AURA_CARD));
    assert_eq!(filter(&NOTHING), None);
}
