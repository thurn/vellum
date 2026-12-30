//! A delayed triggered ability that lasts "for as long as this creature remains tapped"
//! ([`Duration::WhileSource`]): it triggers at each such step until its source untaps, and never
//! again after that (see CR 603.7b), and it doesn't start if its source is untapped already (see
//! CR 611.2b).

use vellum_card::effect::build::{add_counters, carried_object, delay_with, target};
use vellum_card::{Cost, CounterKind, Duration, SourceBound, TargetSpec, Trigger, card};

use super::LAND;
use super::cast::Game;
use crate::facade::card::{Ability, CardDef, Face, ObjectAbility, Players, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, Opt, Profile};

/// "{T}: For as long as this artifact remains tapped, at the beginning of each of your upkeeps, put a
/// mire counter on target land."
static ENGINE: CardDef = card(
    "Test Engine",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::TAP)
            .targeting(&[TargetSpec::permanent(Filter::Types(Types::LAND))])
            .effect(&delay_with(1, target())),
        Ability::triggered(
            &Trigger::step(TurnStep::Upkeep, Players::You)
                .until(Duration::WhileSource(SourceBound::TAPPED)),
        )
        .effect(&add_counters(carried_object(), CounterKind::Mire, 1)),
    ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &ENGINE]);

/// A game in which the starting player has activated the artifact's ability, still on the stack.
fn activated() -> (Game, Slot) {
    let mut g = Game::with(
        &CARDS,
        &[(30, "Test Land"), (4, "Test Engine")],
        Profile::EXACT,
    );
    let engine = g.give(g.me, "Test Engine", Zone::Battlefield);
    g.give(g.me, "Test Land", Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: engine,
        ability: ObjectAbility::own(0),
    });
    (g, engine)
}

#[test]
fn a_source_untapped_before_the_ability_resolves_starts_nothing() {
    for untapped in [false, true] {
        let (mut g, engine) = activated();
        g.s.board().set_tapped(engine, !untapped);
        g.pass_both();
        assert_eq!(g.s.delayed().len(), usize::from(!untapped));
    }
}

#[test]
fn it_ends_for_good_as_its_source_untaps() {
    let (mut g, engine) = activated();
    g.pass_both();
    assert_eq!(g.s.delayed().len(), 1);
    g.s.board().set_tapped(engine, false);
    g.choose(Choice(0));
    g.decide();
    assert_eq!(g.s.delayed().len(), 0, "before any player gets priority");
    g.s.board().set_tapped(engine, true);
    g.choose(Choice(0));
    g.decide();
    assert_eq!(g.s.delayed().len(), 0);
}
