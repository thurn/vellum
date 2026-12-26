//! Which cards count as having a cycling ability, for a permission to cast spells from a graveyard,
//! for a replacement that exiles a card unless it was cycled and for a power that counts cards in a
//! graveyard, with test-only cards.

use vellum_card::effect::build::cards_in;
use vellum_card::{
    Amount, Governed, LayerSpec, Modification, Objects, PtSigns, Replacement, RuleChange, When,
};
use vellum_kernel::event::Sink;
use vellum_kernel::zone::Place;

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

/// "This creature gets +1/+0 for each card with cycling in your graveyard."
static COUNTER: CardDef = vellum_card::card(
    "Test Cycling Counter",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 4)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::HasCycling,
                )),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        })])],
);

/// "Each land card in your hand has cycling {2}."
static HAND_TEACHER: CardDef = vellum_card::card(
    "Test Hand Teacher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Hand),
            ])),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        })],
        grants: &[Ability::cycling(ManaCost::generic(2))],
        ..Face::EMPTY
    }],
);

/// "Each land card you own has cycling {2}", wherever the card is.
static EVERYWHERE_TEACHER: CardDef = vellum_card::card(
    "Test Everywhere Teacher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        })],
        grants: &[Ability::cycling(ManaCost::generic(2))],
        ..Face::EMPTY
    }],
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

static COUNTED: CardTable = CardTable::new(&[
    &LAND,
    &CREATURE,
    &CYCLING_LAND,
    &COUNTER,
    &HAND_TEACHER,
    &EVERYWHERE_TEACHER,
]);
const COUNTED_DECK: &Decklist = &[
    (30, LAND.name),
    (4, CREATURE.name),
    (4, CYCLING_LAND.name),
    (1, COUNTER.name),
    (1, HAND_TEACHER.name),
];

/// The power follows the cards that print cycling into the graveyard of the permanent's controller
/// and out of it. A land that has cycling only while it is in a hand is not one of them.
#[test]
fn a_power_counts_the_cards_with_cycling_in_your_graveyard() {
    let mut g = Game::with(&COUNTED, COUNTED_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let counter = g.give(me, COUNTER.name, Zone::Battlefield);
    g.give(me, HAND_TEACHER.name, Zone::Battlefield);
    let power = |g: &mut Game| {
        g.current();
        i32::from(g.s.power(&g.t, counter))
    };
    assert_eq!(power(&mut g), 0);
    let taught = g.give(me, LAND.name, Zone::Hand);
    (g.s.move_object(&mut Sink::off(), taught, Zone::Graveyard, Place::Top)).unwrap();
    g.give(them, CREATURE.name, Zone::Graveyard);
    assert_eq!(power(&mut g), 0);
    let creature = g.give(me, CREATURE.name, Zone::Hand);
    (g.s.move_object(&mut Sink::off(), creature, Zone::Graveyard, Place::Top)).unwrap();
    let land = g.give(me, CYCLING_LAND.name, Zone::Hand);
    (g.s.move_object(&mut Sink::off(), land, Zone::Graveyard, Place::Top)).unwrap();
    assert_eq!(power(&mut g), 2);
    (g.s.move_object(&mut Sink::off(), land, Zone::Hand, Place::Top)).unwrap();
    assert_eq!(power(&mut g), 1);
    g.s.board().set_controller(counter, them);
    assert_eq!(power(&mut g), 1, "their graveyard has one too");
    (g.s.move_object(&mut Sink::off(), creature, Zone::Exile, Place::Top)).unwrap();
    assert_eq!(power(&mut g), 1, "yours is not counted any more");
}

/// A count of the cards with cycling in a graveyard reads what those cards print, so no table is
/// built with a card that gives cycling to cards there.
#[test]
fn a_table_refuses_cycling_given_to_cards_outside_a_hand() {
    use crate::facade::table::TableError;
    let refused = |card: &'static str| {
        crate::facade::GameTable::new(
            vellum_kernel::format::Format::CONSTRUCTED,
            &COUNTED,
            [&[(4, LAND.name)], &[(1, card)]],
        )
        .err()
    };
    let card = EVERYWHERE_TEACHER.name;
    assert_eq!(refused(card), Some(TableError::Granted { card }));
    assert_eq!(refused(HAND_TEACHER.name), None);
}
