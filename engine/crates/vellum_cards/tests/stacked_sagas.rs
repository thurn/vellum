//! The chapter abilities of several identical Saga tokens that share one slot in a `Large` game.

use crate::million_tokens::{first_main, large_game, put_token_stack};
use vellum_cards::names;
use vellum_engine::ids::Seat;
use vellum_engine::{
    Choice, DecisionKind, Large, Replay, Scratch, State, Step, Zone, apply, next,
};

#[test]
fn each_saga_of_a_stack_has_its_own_chapter_ability() {
    let (t, _) = large_game(
        &[(2, names::THE_WITCHS_VANITY), (30, names::SWAMP)],
        &[(20, names::PLAINS)],
    );
    let mut s = first_main(&t);
    put_token_stack(&t, &mut s, Seat::P0, names::THE_WITCHS_VANITY, 3);
    // Chapter II, "Create a Food token", comes with the second lore counter.
    let foods = |s: &State<Large>| -> u64 {
        (s.battlefield().iter().copied())
            .filter(|&slot| s.object(slot).zone() == Zone::Battlefield)
            .filter(|&slot| s.definition_name(&t, slot) == "Food Token")
            .map(|slot| s.multiplicity(slot))
            .sum()
    };
    let mut x = Scratch::new();
    for _ in 0..500 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        if d.kind == DecisionKind::Priority && s.stack().is_empty() && foods(&s) > 0 {
            break;
        }
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    }
    assert_eq!(foods(&s), 3);
}
