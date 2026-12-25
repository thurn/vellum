//! +X/+Y and -X/-Y counters of every size change power and toughness ([CR 122.1a]): "A +X/+Y
//! counter on a creature or on a creature card in a zone other than the battlefield, where X
//! and Y are numbers, adds X to that object's power and Y to that object's toughness. A -X/-Y
//! counter subtracts from power and toughness similarly." Armor Thrull's +1/+2 counter and
//! Shield Sphere's -0/-1 counter are such.
//!
//! [CR 122.1a]: https://yawgatog.com/resources/magic-rules/#R1221a

use vellum_card::effect::build::{add_counters, target};
use vellum_card::{Ability, AbilityIx, CardDef, Cost, Face, ObjectAbility, TargetSpec, Types};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

static THRULL: CardDef = vellum_card::definition::card(
    "Test Thrull",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&add_counters(target(), CounterKind::PlusOnePlusTwo, 1)),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&add_counters(target(), CounterKind::MinusZeroMinusOne, 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

#[test]
fn counters_of_other_sizes_change_power_and_toughness() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &THRULL]);
    let mut g = Game::with(
        &CARDS,
        &[(30, "Test Land"), (5, "Test Bear"), (1, "Test Thrull")],
        Profile::EXACT,
    );
    let thrull = g.give(g.me, THRULL.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.decide();
    let (power, toughness) = (g.s.derived(bear).power, g.s.derived(bear).toughness);
    for (ability, expected) in [
        (0, (power + 1, toughness + 2)),
        (1, (power + 1, toughness + 1)),
        (1, (power + 1, toughness)),
    ] {
        g.pick(Opt::Activate {
            slot: thrull,
            ability: ObjectAbility::Own(AbilityIx::new(ability)),
        });
        if g.decide().kind == DecisionKind::Target {
            g.pick_object(bear);
        }
        g.pass_both();
        // Advancing to the next decision brings the derived values up to date.
        g.decide();
        assert_eq!(
            (g.s.derived(bear).power, g.s.derived(bear).toughness),
            expected
        );
    }
}
