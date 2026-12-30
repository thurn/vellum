//! "Counter target activated ability. Its controller loses 3 life.", shown with test-only cards:
//! an ability on the stack has a controller, and one that has been countered keeps it.
//!
//! Implements: none. Exercises CR 113.8 and CR 608.2h.

use vellum_card::definition::card;
use vellum_card::effect::build::{controller_of, counter, gain_life, sequence, target, you};
use vellum_card::{Ability, Amount, CardDef, Cost, CostPart, Effect, Face, Filter, Types};
use vellum_card::{ObjectAbility, TargetSpec};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "Discard a land card: You gain 1 life."
static BATTERY: CardDef = card(
    "Test Battery",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
                Types::LAND,
            ))]))
            .effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Counter target activated ability. Its controller loses 3 life."
static REBUKE: CardDef = card(
    "Test Rebuke",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::ability())
            .effect(&sequence(&[
                counter(target()),
                Effect::LoseLife {
                    player: controller_of(target()),
                    amount: Amount::Fixed(3),
                },
            ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BATTERY, &REBUKE]);
const DECK: &Decklist = &[(52, LAND.name), (4, BATTERY.name), (4, REBUKE.name)];

#[test]
fn the_controller_of_a_countered_ability_loses_the_life() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let rebuke = g.give(me, REBUKE.name, Zone::Hand);
    let battery = g.give(them, BATTERY.name, Zone::Battlefield);
    g.give(them, LAND.name, Zone::Hand);
    let (mine, theirs) = (g.s.player(me).life(), g.s.player(them).life());
    g.main(them);
    g.pick(Opt::Activate {
        slot: battery,
        ability: ObjectAbility::own(0),
    });
    g.pick(cast(rebuke));
    g.pass_both();
    assert!(g.s.stack().is_empty(), "the ability was countered");
    assert_eq!(g.s.player(them).life(), theirs - 3);
    assert_eq!(g.s.player(me).life(), mine);
}
