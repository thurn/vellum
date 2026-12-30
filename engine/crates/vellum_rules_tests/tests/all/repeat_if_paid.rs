//! "[Do something] unless you pay {1} and repeat this process" ([`repeat_if_paid`]): the process is
//! repeated after a pass whose cost was paid, and after no other.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::card::ObjectAbility;
use crate::facade::chance::{Chance, Random};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Scratch, Slot};

/// "{0}: Flip a coin. If you win the flip, you gain 10 life. If you lose the flip, you lose 3 life
/// unless you pay {1} and repeat this process."
static SCALES: CardDef = card(
    "Test Scales",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&repeat_if_paid(&sequence(&[
                flip_coin(you()),
                if_else(
                    if_you_win_the_flip(),
                    &gain_life(you(), 10),
                    &unless_pays(&lose_life(you(), 3), you(), mana("{1}")),
                ),
            ]))),
        ])],
);
static ROCK: CardDef = card(
    "Test Rock",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SCALES, &ROCK]);
const DECK: &Decklist = &[(30, LAND.name), (2, SCALES.name), (8, ROCK.name)];

/// Activates the ability with `rocks` mana to spend and the coins falling as `flips` says, and
/// answers each offer to pay with the next of `pays`. The life total afterwards.
fn life_after(rocks: usize, flips: &[bool], pays: &[bool]) -> i64 {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.x = Scratch::recording();
    let mut chance = Chance::default();
    chance.replay(flips.iter().map(|&won| Random::Flip { player: me, won }));
    g.x.events.set_chance(Some(chance));
    let scales: Slot = g.give(me, SCALES.name, Zone::Battlefield);
    for _ in 0..rocks {
        g.give(me, ROCK.name, Zone::Battlefield);
    }
    g.pick(Opt::Activate {
        slot: scales,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    for &pay in pays {
        assert_eq!(g.current().kind, DecisionKind::YesNo);
        g.pick(if pay { Opt::Yes } else { Opt::No });
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(g.s.stack().is_empty());
    vellum_kernel::Number::to_i64(g.s.player(me).life())
}

#[test]
fn a_flip_won_ends_the_process_without_an_offer() {
    assert_eq!(life_after(3, &[true], &[]), 30);
}

#[test]
fn a_cost_paid_repeats_the_process_and_a_cost_declined_ends_it() {
    assert_eq!(life_after(3, &[false], &[false]), 17);
    assert_eq!(life_after(3, &[false, true], &[true]), 30);
    assert_eq!(life_after(3, &[false, false, true], &[true, true]), 30);
    assert_eq!(life_after(3, &[false, false], &[true, false]), 17);
}

/// Who can't pay is not asked (see CR 118.3), and the effect happens.
#[test]
fn the_process_ends_once_the_mana_has_run_out() {
    assert_eq!(life_after(0, &[false], &[]), 17);
    assert_eq!(life_after(1, &[false, false], &[true]), 17);
}
