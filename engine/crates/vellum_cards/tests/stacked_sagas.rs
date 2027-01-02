//! The chapter abilities of several identical Saga tokens that share one slot in a `Large` game.

use crate::million_tokens::{first_main, large_game, put_token_stack};
use vellum_cards::names;
use vellum_engine::ids::Seat;
use vellum_engine::{Choice, DecisionKind, Large, Replay, Scratch, State, Step, Zone, apply, next};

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

#[test]
fn each_stacked_saga_is_sacrificed_as_its_own_final_chapter_resolves() {
    use vellum_card::CounterKind;
    use vellum_cards::{CARDS, derive};
    use vellum_engine::event::Sink;
    use vellum_engine::ids::LargeSlot;
    use vellum_engine::zone::Place;
    use vellum_engine::{Opt, SlotId as _, TurnStep, rederive};
    use vellum_scenario::{Slots, with_layout};

    let card = CARDS
        .cards()
        .iter()
        .copied()
        .find(|c| c.name == names::OF_HERBS_AND_STEWED_RABBIT)
        .unwrap();
    let derived = derive::for_card(card);
    let scenario = derived
        .scenarios
        .iter()
        .find(|sc| sc.name == "generated 8: reach chapter 3 on the battlefield")
        .unwrap();

    let count_sagas = |t: &vellum_engine::GameTable, s: &State<Large>| -> u64 {
        (s.battlefield().iter().copied())
            .filter(|&slot| s.object(slot).zone() == Zone::Battlefield)
            .filter(|&slot| s.definition_name(t, slot) == names::OF_HERBS_AND_STEWED_RABBIT)
            .map(|slot| s.multiplicity(slot))
            .sum()
    };

    with_layout(
        &CARDS,
        scenario,
        Slots::Dealt,
        (),
        |t, s, ()| Ok((t, s.widen())),
        |t, s, ()| Ok((t, s)),
    )
    .map(|(t, mut s)| {
        rederive(&mut s, &t).unwrap();
        let saga_slot = (s.battlefield().iter().copied())
            .find(|&slot| s.definition_name(&t, slot) == names::OF_HERBS_AND_STEWED_RABBIT)
            .unwrap();
        let what = s.copiable(saga_slot);
        let owner = s.controller(saga_slot);
        let lore = s.counters_of(saga_slot, CounterKind::Lore);
        s.move_object(&mut Sink::off(), saga_slot, Zone::Library, Place::Bottom)
            .unwrap();
        let free = LargeSlot::pool()
            .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
            .unwrap();
        s.make_token_stack(&t, free, owner, what, 3).unwrap();
        s.move_object(&mut Sink::off(), free, Zone::Battlefield, Place::Top)
            .unwrap();
        s.board()
            .set_counters(free, CounterKind::Lore, lore)
            .unwrap();
        rederive(&mut s, &t).unwrap();

        let mut x = Scratch::new();
        let mut counts_on_stack = Vec::new();
        for _ in 0..20 {
            let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
                panic!("the game ended");
            };
            if s.turn().step() == TurnStep::PrecombatMain {
                counts_on_stack.push(count_sagas(&t, &s));
                if s.stack().is_empty() && s.triggers().is_empty() {
                    break;
                }
            }
            let choice = if d.kind == DecisionKind::Priority {
                d.candidates
                    .options()
                    .position(|o| matches!(o, Opt::Pass))
                    .map_or(Choice(0), Choice::at)
            } else {
                Choice(0)
            };
            apply(&mut s, &t, &mut x, &mut Replay, choice);
        }
        // As each of the three chapter III triggers resolves, one Saga token is sacrificed,
        // matching three Sagas in separate slots (CR 715.4).
        assert_eq!(counts_on_stack, vec![3, 2, 1, 0]);
    })
    .unwrap();
}

#[test]
fn each_stacked_saga_is_sacrificed_even_when_its_final_chapter_fizzles() {
    use vellum_card::CounterKind;
    use vellum_cards::{CARDS, derive};
    use vellum_engine::event::Sink;
    use vellum_engine::ids::LargeSlot;
    use vellum_engine::zone::Place;
    use vellum_engine::{Opt, SlotId as _, TurnStep, rederive};
    use vellum_scenario::{Slots, with_layout};

    let card_name = "Kraven's Last Hunt";
    let card = CARDS
        .cards()
        .iter()
        .copied()
        .find(|c| c.name == card_name)
        .unwrap();
    let derived = derive::for_card(card);
    let scenario = derived
        .scenarios
        .iter()
        .find(|sc| sc.name == "generated 41: reach chapter 3 on the battlefield")
        .unwrap();

    let (t, mut s) = with_layout(
        &CARDS,
        scenario,
        Slots::Dealt,
        (),
        |t, s, ()| Ok((t, s.widen())),
        |t, s, ()| Ok((t, s)),
    )
    .unwrap();
    rederive(&mut s, &t).unwrap();
    let saga_slot = (s.battlefield().iter().copied())
        .find(|&slot| s.definition_name(&t, slot) == card_name)
        .unwrap();
    let what = s.copiable(saga_slot);
    let owner = s.controller(saga_slot);
    let lore = s.counters_of(saga_slot, CounterKind::Lore);
    s.move_object(&mut Sink::off(), saga_slot, Zone::Library, Place::Bottom)
        .unwrap();
    let free = LargeSlot::pool()
        .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
        .unwrap();
    s.make_token_stack(&t, free, owner, what, 3).unwrap();
    s.move_object(&mut Sink::off(), free, Zone::Battlefield, Place::Top)
        .unwrap();
    s.board()
        .set_counters(free, CounterKind::Lore, lore)
        .unwrap();
    rederive(&mut s, &t).unwrap();

    let count_sagas = |s: &State<Large>| -> u64 {
        (s.battlefield().iter().copied())
            .filter(|&slot| s.object(slot).zone() == Zone::Battlefield)
            .filter(|&slot| s.definition_name(&t, slot) == card_name)
            .map(|slot| s.multiplicity(slot))
            .sum()
    };

    let mut x = Scratch::new();
    let mut counts_on_stack = Vec::new();
    for _ in 0..20 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        if s.turn().step() == TurnStep::PrecombatMain {
            counts_on_stack.push(count_sagas(&s));
            if s.stack().is_empty() && s.triggers().is_empty() {
                break;
            }
        }
        let choice = if d.kind == DecisionKind::Priority {
            d.candidates
                .options()
                .position(|o| matches!(o, Opt::Pass))
                .map_or(Choice(0), Choice::at)
        } else {
            Choice(0)
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    // The second chapter III trigger loses its graveyard target after the first resolves,
    // and its Saga token must still be sacrificed once that trigger leaves the stack (CR 715.4).
    assert_eq!(counts_on_stack, vec![3, 2, 1, 0]);
}
