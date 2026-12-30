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
