//! Which cards count as having a cycling ability, for a permission to cast spells from a graveyard
//! and for a replacement that exiles a card unless it was cycled, with test-only cards.

use vellum_card::{Governed, LayerSpec, Modification, Objects, Replacement, RuleChange, When};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{Ability, CardDef, Face, ManaCost, Players, Types};
use crate::facade::filter::Filter;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

static CREATURE: CardDef = vellum_card::card(
    "Test Cycling Creature",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(2),
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::cycling(ManaCost::generic(2))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CYCLING_LAND: CardDef = vellum_card::card(
    "Test Cycling Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::cycling(ManaCost::generic(2))])],
);

/// "You may cast spells that have a cycling ability from your graveyard."
static PERMISSION: CardDef = vellum_card::card(
    "Test Cycling Permission",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromGraveyard {
                spells: Filter::HasCycling,
                parts: &[],
                enters_with: None,
            },
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "If a card that has a cycling ability would be put into your graveyard from anywhere and it
/// wasn't cycled, exile it instead."
static EXILER: CardDef = vellum_card::card(
    "Test Cycling Exiler",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::put_into_not_cycled(
            &Filter::All(&[
                Filter::Owned(&Players::You),
                Filter::Not(&Filter::Token),
                Filter::HasCycling,
            ]),
            Zone::Graveyard,
            Zone::Exile,
        ))])],
);

/// "Creatures lose all abilities."
static HUSHER: CardDef = vellum_card::card(
    "Test Cycling Husher",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &CREATURE,
    &CYCLING_LAND,
    &PERMISSION,
    &EXILER,
    &HUSHER,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, CREATURE.name),
    (4, CYCLING_LAND.name),
    (1, PERMISSION.name),
    (1, EXILER.name),
    (1, HUSHER.name),
];

/// A land is never cast (see CR 305.9), so the client must not show one as castable, though its
/// face has the cycling ability the permission asks for.
#[test]
fn a_permission_to_cast_spells_marks_no_land_as_castable() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..2 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g.give(g.me, PERMISSION.name, Zone::Battlefield);
    let creature = g.give(g.me, CREATURE.name, Zone::Graveyard);
    let land = g.give(g.me, CYCLING_LAND.name, Zone::Graveyard);
    assert!(index_of(&g.current(), cast(creature)).is_some());
    let castable = crate::facade::casting::castable_from_graveyard(&g.s, &g.t, g.me);
    assert!(castable.contains(creature));
    assert!(!castable.contains(land));
}

/// The replacement asks what the permanent is as it leaves, not what its card prints, so one that
/// lost cycling on the battlefield is put into the graveyard. `XMage` and Forge both read the card
/// and exile it, against a ruling on the card that says this, so no scenario they play shows it.
#[test]
fn a_creature_that_lost_cycling_dies_and_one_that_has_it_is_exiled() {
    for (hushed, zone) in [(false, Zone::Exile), (true, Zone::Graveyard)] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        g.give(g.me, EXILER.name, Zone::Battlefield);
        if hushed {
            g.give(g.me, HUSHER.name, Zone::Battlefield);
        }
        let creature = g.give(g.me, CREATURE.name, Zone::Battlefield);
        g.current();
        let (to, reason) = (Zone::Graveyard, Reason::Destroy);
        event::move_one(&mut g.s, &g.t, &mut g.x.events, creature, to, reason).unwrap();
        assert_eq!(g.s.object(creature).zone(), zone, "hushed: {hushed}");
    }
}
