//! "Other creatures you control have [ability]", said with a filter that leaves out the permanent
//! with the ability, so the layers and the reference must agree on which permanent that is
//! ([CR 613.1f]): "Layer 6: Ability-adding effects, keyword counters, ability-removing effects,
//! and effects that say an object can't have an ability are applied."
//!
//! [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f

use vellum_card::effect::build::{draw, you};
use vellum_card::{Cost, Objects};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::card::{Ability, CardDef, Face, LayerSpec, Modification, Types};
use crate::facade::filter::Filter;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile, continuous::layers, reference};

/// "{T}: Draw a card."
static TAP_TO_DRAW: [Ability; 1] = [Ability::activated(Cost::TAP).effect(&draw(you(), 1))];

/// "Other creatures have '{T}: Draw a card.'"
static LORD: CardDef = CardDef {
    name: "Test Lord",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::OneOf(&Objects::This)),
                ]),
            },
            condition: None,
            modifications: &[Modification::grant(0)],
        })],
        grants: &TAP_TO_DRAW,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &LORD]);

const DECK: &Decklist = &[(30, "Test Land"), (8, "Test Bear"), (4, "Test Lord")];

#[test]
fn a_filter_that_leaves_out_the_source_agrees_with_the_reference() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let lord = g.give(me, "Test Lord", Zone::Battlefield);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let granted = |g: &Game, slot| g.s.abilities(&g.t, slot).count();

    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    reference::check_references(&g.s, &g.t).unwrap();
    assert_eq!((granted(&g, lord), granted(&g, bear)), (1, 1));

    // Each lord grants the other the ability, and neither grants it to itself.
    let second = g.give(me, "Test Lord", Zone::Battlefield);
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    reference::check_references(&g.s, &g.t).unwrap();
    assert_eq!(granted(&g, lord), 2);
    assert_eq!(granted(&g, second), 2);
    assert_eq!(granted(&g, bear), 2);
}
