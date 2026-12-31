//! A card that names a starting life total reads its own controller's, in a format whose players
//! begin at different ones ([CR 904.5]): "The archenemy's starting life total is 40. Each other
//! player's starting life total is 20." No scenario deals such a format.
//!
//! [CR 904.5]: https://yawgatog.com/resources/magic-rules/#R9045

use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, GameTable, Large, Opt, Profile, Replay, Scratch, Seat, State, Step, TurnStep, Zone,
    apply, next,
};
use vellum_module_testing::teams::ARCHENEMY;

/// Whether Angel of Destiny triggers at the end step of `player`, who controls it at `life`: "if
/// you have at least 15 life more than your starting life total". The player holds an instant they
/// can cast, because the game asks for priority only where a player can act.
fn triggers(player: Seat, life: i64) -> bool {
    let deck: &[(u8, &str)] = &[
        (20, names::ANGEL_OF_DESTINY),
        (20, names::PLAINS),
        (20, names::SWORDS_TO_PLOWSHARES),
    ];
    let t = GameTable::for_seats(ARCHENEMY, &CARDS, &[deck; 3], &[]).unwrap();
    let mut s = State::<Large>::deal(&t, 1, Profile::EXACT).unwrap();
    for (name, zone) in [
        (names::ANGEL_OF_DESTINY, Zone::Battlefield),
        (names::PLAINS, Zone::Battlefield),
        (names::SWORDS_TO_PLOWSHARES, Zone::Hand),
    ] {
        let card = (s.library(player).iter().copied())
            .find(|&slot| s.definition_name(&t, slot) == name)
            .unwrap();
        s.board().place(card, zone).unwrap();
    }
    s.board().set_life(player, life);
    s.board().begin_at(3, player, TurnStep::PostcombatMain);
    let mut x = Scratch::new();
    loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(outcome) => panic!("the game ended: {outcome:?} in {:?}", s.turn()),
        };
        assert_eq!(s.turn().active(), player, "the end step was skipped");
        if s.turn().step() == TurnStep::End {
            return !s.stack().is_empty();
        }
        let pass = (d.candidates.options())
            .position(|option| option == Opt::Pass)
            .expect("a player with priority may pass");
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(pass));
    }
}

#[test]
fn angel_of_destiny_compares_with_its_controllers_own_starting_life() {
    // The archenemy's opponents take one turn together, whose active seat is the first of them, P1.
    // A step's abilities trigger for that seat alone so far, so P2's are not asked about here.
    for (player, starting) in [(Seat::P0, 40), (Seat::P1, 20)] {
        assert!(triggers(player, starting + 15), "{player:?}");
        assert!(!triggers(player, starting + 14), "{player:?}");
    }
}
