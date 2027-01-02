//! "For each permanent, choose a counter on it. You may put an additional counter of that kind
//! on that permanent" with tokens that share a slot, with test-only cards.
//!
//! Implements: none. Exercises CR 122.1.

use vellum_card::ChoiceEffect;
use vellum_card::effect::build::{add_counters, permanents, sequence};
use vellum_card::prelude::*;

use super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};
use crate::facade::state::CounterKind;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Replay, Scratch, apply};

static GOBLIN: CardDef = card(
    "Test Goblin",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)],
);

/// Puts a +1/+1 counter on each creature, then asks which of them get another.
static TALLY: CardDef = card(
    "Test Tally",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[
            add_counters(
                permanents(Filter::Types(Types::CREATURE)),
                CounterKind::PlusOne,
                1,
            ),
            Effect::Choice(ChoiceEffect::AddOneCounterEach(Filter::Types(
                Types::CREATURE,
            ))),
        ]))])],
);

static CARDS: CardTable = CardTable::new(&[&GOBLIN, &TALLY]);
const DECK: &Decklist = &[(59, "Test Tally"), (1, "Test Goblin")];

#[test]
fn some_tokens_of_a_stack_get_another_counter_each_and_the_rest_do_not() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let stack = put_token_stack_on_battlefield(&t, &mut s, me, &GOBLIN, 3);
    let mut x = Scratch::new();
    let (mut cast, mut taken) = (false, 0);
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if cast && d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        let wanted = |opt| match opt {
            Opt::Cast { .. } => !cast,
            Opt::Object(slot) => taken < 2 && slot == stack,
            Opt::Done => taken == 2,
            _ => false,
        };
        let options = || (0..d.len()).filter_map(|i| d.candidates.option(Choice::at(i)));
        let at = (options().position(wanted))
            .or_else(|| options().position(|opt| matches!(opt, Opt::Pass)))
            .unwrap_or(0);
        if d.kind == DecisionKind::ChooseUpTo {
            assert_eq!(usize::from(d.prompt.most), 3, "{d:?}");
            taken += usize::from(taken < 2);
        }
        cast |= matches!(options().nth(at), Some(Opt::Cast { .. }));
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at));
    }
    let counters: u64 = (s.battlefield().iter())
        .map(|&slot| s.counters_of(slot, CounterKind::PlusOne) * s.multiplicity(slot))
        .sum();
    let tokens: u64 = s
        .battlefield()
        .iter()
        .map(|&slot| s.multiplicity(slot))
        .sum();
    assert_eq!(tokens, 3);
    assert_eq!(counters, 5);
}

static ITS_COUNTERS: Amount = Amount::Counters(Objects::Those, CounterKind::PlusOne);

/// "Each creature you control gets +1/+1 for each +1/+1 counter on it."
static COUNTER_LORD: CardDef = card(
    "Test Counter Lord",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::plus_pt_by(&ITS_COUNTERS, &ITS_COUNTERS)],
        })])],
);

/// A creature with a level-style self-only static ability that grants an anthem to other
/// creatures you control.
static LEVEL_LORD: CardDef = card(
    "Test Level Lord",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::static_ability(&LayerSpec::leveled_from::<2>(&[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::grant(0),
        ]))])
        .grants(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        })])],
);

static STATIC_CARDS: CardTable = CardTable::new(&[&GOBLIN, &TALLY, &COUNTER_LORD, &LEVEL_LORD]);
const STATIC_DECK: &Decklist = &[
    (56, "Test Tally"),
    (2, "Test Goblin"),
    (1, "Test Counter Lord"),
    (1, "Test Level Lord"),
];

/// Each token in a shared stack reads its own +1/+1 counters for a bonus over affected creatures,
/// never the stack's multiplicity times its counters.
#[test]
fn each_creature_counts_its_own_counters_in_a_stack() {
    let (t, mut s) = large_game_of(&STATIC_CARDS, STATIC_DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, me, &COUNTER_LORD, 1);
    let stack = put_token_stack_on_battlefield(&t, &mut s, me, &GOBLIN, 3);
    s.board()
        .set_counters(stack, CounterKind::PlusOne, 2)
        .unwrap();
    let _ = refresh_and_decide(&t, &mut s);
    // Base 1/1 + 2 from two +1/+1 counters + 2 from the static bonus = 5/5 (not 9/9).
    assert_eq!(s.power(&t, stack), 5);
    assert_eq!(s.toughness(&t, stack), 5);
}

/// A self-only static ability that grants an anthem to other creatures keeps tokens of that card
/// out of a shared slot, so three tokens each receive +2/+2 from their two twins.
#[test]
fn granted_non_self_static_prevents_stacking() {
    let (t, mut s) = large_game_of(&STATIC_CARDS, STATIC_DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let first = put_token_stack_on_battlefield(&t, &mut s, me, &LEVEL_LORD, 1);
    s.board()
        .set_counters(first, CounterKind::Level, 2)
        .unwrap();
    assert!(!vellum_engine::can_stack(&t, &s.copiable(first)));
    let _ = put_token_stack_on_battlefield(&t, &mut s, me, &LEVEL_LORD, 1);
    let _ = put_token_stack_on_battlefield(&t, &mut s, me, &LEVEL_LORD, 1);
    let slots = s.battlefield().to_vec();
    for slot in slots {
        s.board().set_counters(slot, CounterKind::Level, 2).unwrap();
    }
    let _ = refresh_and_decide(&t, &mut s);
    assert_eq!(s.battlefield().len(), 3);
    for &slot in s.battlefield() {
        assert_eq!(s.power(&t, slot), 4);
        assert_eq!(s.toughness(&t, slot), 4);
    }
}
