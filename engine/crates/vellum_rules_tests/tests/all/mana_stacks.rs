//! Paying mana costs from stacks of identical mana tokens in `State<Large>`, where one slot
//! stands for many tokens and a payment counts each of them as a source.

use vellum_card::prelude::{
    Ability, Amount, CardDef, CounterKind, Face, ManaColor, ManaCost, ManaSet, Replacement, Types,
    card,
};
use vellum_card::{Chosen, Cost, CostAction, CostPart, Filter, Measure};
use vellum_kernel::query::Copiable;
use vellum_kernel::zone::Place;

use super::LAND;
use super::cast::{Game, TREASURE};
use crate::facade::card::{Castings, FaceIx};
use crate::facade::ids::{LargeCardIx, LargeSlot, Seat, SlotId as _};
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, next,
};

static X_AMOUNT: Amount = Amount::X;

/// "{X}: This artifact enters with X charge counters on it.", so that the counters say how much
/// mana a payment found.
static X_ARTIFACT: CardDef = card(
    "Test Stack X Artifact",
    &[Face::EMPTY
        .cost(ManaCost::X)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &X_AMOUNT,
        ))])],
);

/// "{T}: Add {C}." on an artifact: a token whose mana a payment taps for and keeps.
static ROCK: CardDef = card(
    "Test Stack Rock",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);

/// "Tap two untapped creatures you control: Add {C}."
static PAIR_TAPPER: CardDef = card(
    "Test Stack Pair Tapper",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                    measure: Measure::Count(2),
                    other: false,
                },
            )]),
            ManaSet::one(ManaColor::Colorless),
        )])],
);
static CREATURE: CardDef = card(
    "Test Stack Creature",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)],
);

/// "{2}" sorcery with no effect.
static TWO_MANA_SPELL: CardDef = card(
    "Test Stack Two-Mana Spell",
    &[Face::EMPTY
        .cost(vellum_card::mana("{2}"))
        .types(Types::SORCERY)],
);

/// "{1}: Add {B}. Activate no more than three times each turn."
static THRICE: CardDef = card(
    "Test Stack Thrice",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::mana(vellum_card::mana("{1}")),
            ManaSet::one(ManaColor::Black),
        )
        .activate_three_times_each_turn()])],
);

/// "{B}{B}{B}{B}{B}" sorcery with no effect.
static FIVE_BLACK: CardDef = card(
    "Test Stack Five Black",
    &[Face::EMPTY
        .cost(vellum_card::mana("{B}{B}{B}{B}{B}"))
        .types(Types::SORCERY)],
);

static TABLE: CardTable = CardTable::new(&[
    &LAND,
    &THRICE,
    &FIVE_BLACK,
    &X_ARTIFACT,
    &ROCK,
    &TREASURE,
    &PAIR_TAPPER,
    &CREATURE,
    &TWO_MANA_SPELL,
]);

// The tokens are in the deck only so that the game table indexes them.
static DECK: &Decklist = &[
    (2, X_ARTIFACT.name),
    (1, ROCK.name),
    (1, TREASURE.name),
    (1, PAIR_TAPPER.name),
    (1, CREATURE.name),
    (1, TWO_MANA_SPELL.name),
    (1, THRICE.name),
    (1, FIVE_BLACK.name),
    (31, "Test Land"),
];

/// Puts a stack of `count` tokens of `def` onto the battlefield under `owner`'s control.
pub(super) fn token_stack(
    t: &GameTable,
    s: &mut State<Large>,
    owner: Seat,
    def: &CardDef,
    count: u64,
) {
    let card = t.index_of::<LargeCardIx>(def).unwrap();
    let slot = LargeSlot::pool()
        .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
        .expect("a free pool slot");
    s.make_token_stack(t, slot, owner, Copiable::of_card(card), count)
        .unwrap();
    s.move_object(
        &mut vellum_kernel::event::Sink::off(),
        slot,
        Zone::Battlefield,
        Place::Top,
    )
    .unwrap();
}

fn find(d: &Decision<Large>, opt: Opt<Large>) -> Choice {
    let i = (0..d.candidates.len())
        .find(|&i| d.candidates.option(Choice(i as u16)) == Some(opt))
        .expect("expected option in decision");
    Choice(i as u16)
}

/// Casts the X artifact with token stacks of `stacks` sizes of `def` and nothing else to pay
/// with, choosing the largest X offered, and returns that X and the counters it entered with.
fn largest_x(def: &CardDef, stacks: &[u64]) -> (u64, u64) {
    let mut g = Game::with(&TABLE, DECK, Profile::EXACT);
    let me = g.me;
    let spell = g.give(me, X_ARTIFACT.name, Zone::Hand);
    let mut large = g.s.widen();
    let spell: LargeSlot = spell.to().unwrap();
    for &count in stacks {
        token_stack(&g.t, &mut large, me, def, count);
    }
    let mut x = Scratch::<Large>::new();
    let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
        panic!("expected priority");
    };
    let cast = Opt::Cast {
        slot: spell,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    };
    apply(&mut large, &g.t, &mut x, &mut Replay, find(&d, cast));
    let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
        panic!("expected the X decision");
    };
    assert_eq!(d.kind, DecisionKind::X);
    let most = (0..d.candidates.len())
        .filter_map(|i| match d.candidates.option(Choice(i as u16)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .max()
        .expect("a number option");
    apply(
        &mut large,
        &g.t,
        &mut x,
        &mut Replay,
        find(&d, Opt::Number(most)),
    );
    loop {
        match next(&mut large, &g.t, &mut x, &mut Replay) {
            Step::Decide(d) => {
                if d.kind == DecisionKind::Priority && d.player == me && large.stack().is_empty() {
                    break;
                }
                apply(&mut large, &g.t, &mut x, &mut Replay, Choice(0));
            }
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }
    (most, large.counters_of(spell, CounterKind::Charge))
}

#[test]
fn one_stack_of_300_rocks_pays_x_of_300() {
    assert_eq!(largest_x(&ROCK, &[300]), (300, 300));
}

#[test]
fn one_stack_of_300_treasures_pays_x_of_300() {
    assert_eq!(largest_x(&TREASURE, &[300]), (300, 300));
}

#[test]
fn two_stacks_of_200_rocks_pay_x_of_400() {
    assert_eq!(largest_x(&ROCK, &[200, 200]), (400, 400));
}

#[test]
fn two_stacks_of_200_treasures_pay_x_of_400() {
    assert_eq!(largest_x(&TREASURE, &[200, 200]), (400, 400));
}

#[test]
fn twenty_distinct_extra_sources_pay_x_of_twenty_in_large() {
    const COUNT: usize = 20;
    let defs: Vec<&'static CardDef> = (0..COUNT)
        .map(|i| {
            let name: &'static str = Box::leak(format!("Test Extra Source #{i}").into_boxed_str());
            &*Box::leak(Box::new(CardDef { name, ..TREASURE }))
        })
        .collect();
    let mut all_cards: Vec<&'static CardDef> = vec![&LAND, &X_ARTIFACT];
    all_cards.extend_from_slice(&defs);
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new(Box::leak(
        all_cards.into_boxed_slice(),
    ))));
    let mut deck: Vec<(u8, &'static str)> = defs.iter().map(|d| (1, d.name)).collect();
    deck.push((1, X_ARTIFACT.name));
    deck.push((19, LAND.name));
    let deck: &'static Decklist = Box::leak(deck.into_boxed_slice());

    let mut g = Game::with(table, deck, Profile::EXACT);
    let me = g.me;
    let spell = g.give(me, X_ARTIFACT.name, Zone::Hand);
    let mut large = g.s.widen();
    let spell: LargeSlot = spell.to().unwrap();
    for def in &defs {
        token_stack(&g.t, &mut large, me, def, 1);
    }
    let mut x = Scratch::<Large>::new();
    let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
        panic!("expected priority");
    };
    let cast = Opt::Cast {
        slot: spell,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    };
    apply(&mut large, &g.t, &mut x, &mut Replay, find(&d, cast));
    let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
        panic!("expected the X decision");
    };
    assert_eq!(d.kind, DecisionKind::X);
    let most = (0..d.candidates.len())
        .filter_map(|i| match d.candidates.option(Choice(i as u16)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .max()
        .expect("a number option");
    apply(
        &mut large,
        &g.t,
        &mut x,
        &mut Replay,
        find(&d, Opt::Number(most)),
    );
    loop {
        match next(&mut large, &g.t, &mut x, &mut Replay) {
            Step::Decide(d) => {
                if d.kind == DecisionKind::Priority && d.player == me && large.stack().is_empty() {
                    break;
                }
                apply(&mut large, &g.t, &mut x, &mut Replay, Choice(0));
            }
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }
    assert_eq!(most, COUNT as u64);
    assert_eq!(large.counters_of(spell, CounterKind::Charge), COUNT as u64);
}

/// A mana ability that taps two creatures takes both from one stack of tokens and leaves the
/// rest of the stack untapped, and is offered only while two are left.
#[test]
fn a_stack_of_tokens_pays_an_outlet_that_taps_two() {
    for (count, times) in [(1, 0), (2, 1), (3, 1), (5, 2)] {
        let mut g = Game::with(&TABLE, DECK, Profile::EXACT);
        let me = g.me;
        let tapper = g.give(me, PAIR_TAPPER.name, Zone::Battlefield);
        let mut large = g.s.widen();
        let tapper: LargeSlot = tapper.to().unwrap();
        token_stack(&g.t, &mut large, me, &CREATURE, count);
        let mut x = Scratch::<Large>::new();
        let mut activated = 0;
        loop {
            let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
                panic!("expected priority");
            };
            assert_eq!(
                d.kind,
                DecisionKind::Priority,
                "identical tokens ask nothing"
            );
            let offer = (0..d.candidates.len()).find(|&i| {
                matches!(d.candidates.option(Choice(i as u16)),
                    Some(Opt::Activate { slot, .. }) if slot == tapper)
            });
            let Some(i) = offer else { break };
            apply(&mut large, &g.t, &mut x, &mut Replay, Choice(i as u16));
            activated += 1;
            assert_eq!(
                large.player(me).mana().amounts()[ManaColor::Colorless.index()],
                activated,
            );
        }
        assert_eq!(activated, times, "{count} tokens");
    }
}

/// Four tokens of one stack pay {2} through two activations while a spell is cast, and three
/// don't, so the spell is offered only beside four (CR 605.3a). The board has no other mana.
#[test]
fn a_stack_of_tokens_pays_a_spell_through_two_activations() {
    for (count, offered) in [(3, false), (4, true), (40, true)] {
        let mut g = Game::with(&TABLE, DECK, Profile::EXACT);
        let me = g.me;
        g.give(me, PAIR_TAPPER.name, Zone::Battlefield);
        let spell = g.give(me, TWO_MANA_SPELL.name, Zone::Hand);
        let mut large = g.s.widen();
        let spell: LargeSlot = spell.to().unwrap();
        token_stack(&g.t, &mut large, me, &CREATURE, count);
        let mut x = Scratch::<Large>::new();
        let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
            panic!("expected priority");
        };
        let cast = Opt::Cast {
            slot: spell,
            face: FaceIx::FRONT,
            costs: Castings::NONE,
        };
        let options = 0..d.candidates.len();
        let offer = options
            .map(|i| Choice(i as u16))
            .find(|&c| d.candidates.option(c) == Some(cast));
        assert_eq!(offer.is_some(), offered, "{count} tokens");
        let Some(offer) = offer else { continue };
        apply(&mut large, &g.t, &mut x, &mut Replay, offer);
        // Every answer the payment offers keeps the spell payable, so the first will do.
        while large.object(spell).zone() != Zone::Graveyard {
            let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
                panic!("expected a payment question");
            };
            assert!(!d.is_empty());
            apply(&mut large, &g.t, &mut x, &mut Replay, Choice(0));
        }
        let tapped: u64 = (large.battlefield().iter())
            .filter(|&&slot| large.object(slot).is_tapped())
            .map(|&slot| large.multiplicity(slot))
            .sum();
        assert_eq!(tapped, 4, "{count} tokens");
    }
}

/// Each token of a stack may be activated three times each turn, so two of them make the five black
/// mana of a spell from five colorless, and one doesn't.
#[test]
fn each_token_of_a_stack_makes_mana_three_times() {
    for (count, castable) in [(1, false), (2, true)] {
        let mut g = Game::with(&TABLE, DECK, Profile::EXACT);
        let me = g.me;
        let spell = g.give(me, FIVE_BLACK.name, Zone::Hand);
        let mut large = g.s.widen();
        let spell: LargeSlot = spell.to().unwrap();
        token_stack(&g.t, &mut large, me, &THRICE, count);
        token_stack(&g.t, &mut large, me, &ROCK, 5);
        let mut x = Scratch::<Large>::new();
        let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
            panic!("expected priority");
        };
        let cast = (0..d.candidates.len()).map(|i| Choice(i as u16)).find(
            |&i| matches!(d.candidates.option(i), Some(Opt::Cast { slot, .. }) if slot == spell),
        );
        assert_eq!(cast.is_some(), castable, "{count} tokens");
        let Some(cast) = cast else { continue };
        apply(&mut large, &g.t, &mut x, &mut Replay, cast);
        while large.object(spell).zone() != Zone::Graveyard {
            let Step::Decide(_) = next(&mut large, &g.t, &mut x, &mut Replay) else {
                panic!("the spell resolves");
            };
            apply(&mut large, &g.t, &mut x, &mut Replay, Choice(0));
        }
        assert_eq!(large.player(me).mana().amounts(), [0; 6]);
    }
}
