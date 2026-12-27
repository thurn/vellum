//! "Target creature and/or other planeswalker": "other" in one alternative of a target's filter
//! leaves out the ability's source as a planeswalker, and not as a creature. Sorin, Lord of
//! Innistrad's ruling says that he can be a target of his own ability while he is a creature.

use vellum_card::effect::build::{destroy, target};
use vellum_card::{Filter, Objects, TargetKind, TargetSpec};

use super::LAND;
use super::cast::{Game, index_of, object_index};
use super::events::resolve_all;
use crate::facade::card::{Ability, CardDef, Face, ObjectAbility, Types};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const EITHER: Filter = Filter::AnyOf(&[
    Filter::Types(Types::CREATURE),
    Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Not(&Filter::OneOf(&Objects::This)),
    ]),
]);

/// "+1: Destroy target creature or other planeswalker."
const DESTROY: Ability = Ability::loyalty(1)
    .target(&TargetSpec::one(TargetKind::Permanent, EITHER))
    .effect(&destroy(target()));

const fn walker(types: Types) -> Face {
    Face {
        types,
        power: Some(3),
        toughness: Some(3),
        loyalty: Some(3),
        has_mana_cost: true,
        abilities: &[DESTROY],
        ..Face::EMPTY
    }
}

static WALKER: CardDef = vellum_card::prelude::card("Test Walker", &[walker(Types::PLANESWALKER)]);
/// The same planeswalker while it is a creature too.
static LIVING: CardDef = vellum_card::prelude::card(
    "Test Living Walker",
    &[walker(Types::PLANESWALKER.union(Types::CREATURE))],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &WALKER, &LIVING]);
const DECK: &Decklist = &[(9, LAND.name), (3, WALKER.name), (3, LIVING.name)];

const fn activation(slot: crate::facade::ids::Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

#[test]
fn a_planeswalker_is_no_other_planeswalker() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let walker = g.give(me, WALKER.name, Zone::Battlefield);
    // Alone, it has no legal target, so its ability can't be activated.
    let d = g.current();
    assert_eq!(index_of(&d, activation(walker)), None);

    let theirs = g.give(them, WALKER.name, Zone::Battlefield);
    let third = g.give(them, LIVING.name, Zone::Battlefield);
    g.pick(activation(walker));
    let d = g.decide();
    assert_eq!(object_index(&d, walker), None);
    assert!(object_index(&d, theirs).is_some());
    assert!(object_index(&d, third).is_some());
    g.pick_object(theirs);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
}

#[test]
fn a_planeswalker_that_is_a_creature_can_be_its_own_target() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let living = g.give(me, LIVING.name, Zone::Battlefield);
    let theirs = g.give(them, WALKER.name, Zone::Battlefield);
    g.pick(activation(living));
    let d = g.decide();
    assert!(object_index(&d, theirs).is_some());
    g.pick_object(living);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(living).zone(), Zone::Graveyard);
}
