//! "This creature can't be equipped." ([`PermanentRule::CantBeEquipped`]): equip may target it and
//! moves nothing, and an Equipment on it becomes unattached (see CR 704.5n).

use vellum_card::ObjectAbility;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::continuous::layers;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face::EMPTY.cost(ManaCost::NONE);

static BRAWLER: CardDef = card(
    "Test Brawler",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::This,
                rule: PermanentRule::CantBeEquipped,
            },
            when: When::AsUsual,
        })])],
);
static BLADE: CardDef = card(
    "Test Blade",
    &[Face {
        subtypes: vellum_card::SubtypeWords::new(Subtypes::of(&[Subtype::Equipment])),
        ..FREE.types(Types::ARTIFACT)
    }
    .abilities(&[Ability::equip(ManaCost::NONE)])],
);
/// "Creatures lose all abilities."
static DULL: CardDef = card(
    "Test Dull",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(creature()),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BRAWLER, &BLADE, &DULL]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, BRAWLER.name),
    (2, BLADE.name),
    (2, DULL.name),
];

fn equip(g: &mut Game, blade: Slot, creature: Slot) {
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    g.pick(Opt::Activate {
        slot: blade,
        ability: ObjectAbility::own(0),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(creature);
    }
    g.pass_both();
}

#[test]
fn equipment_moves_onto_it_only_while_it_has_lost_the_ability() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let brawler = g.give(g.me, BRAWLER.name, Zone::Battlefield);
    let blade = g.give(g.me, BLADE.name, Zone::Battlefield);
    equip(&mut g, blade, brawler);
    assert_eq!(g.s.object(blade).attached_to(), None);

    let dull = g.give(g.me, DULL.name, Zone::Battlefield);
    equip(&mut g, blade, brawler);
    assert_eq!(g.s.object(blade).attached_to(), Some(brawler));

    g.s.move_object(&mut Sink::off(), dull, Zone::Graveyard, Place::Top)
        .unwrap();
    // The next player to get priority finds the state-based action done (see CR 704.3).
    g.decide();
    assert_eq!(g.s.object(blade).attached_to(), None);
}

/// "As this Equipment becomes attached to a creature, choose a color. Equipped creature has
/// protection from the last chosen color."
static SANCTUARY: CardDef = card(
    "Test Sanctuary",
    &[Face {
        subtypes: vellum_card::SubtypeWords::new(Subtypes::of(&[Subtype::Equipment])),
        ..FREE.types(Types::ARTIFACT)
    }
    .abilities(&[
        Ability::equip(ManaCost::NONE),
        Ability::replacing(&Replacement::choose_value_as_attached(
            &creature(),
            ChosenKind::Color,
            None,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::ChosenColor)],
        }),
    ])],
);
static PLAIN: CardDef = card(
    "Test Plain",
    &[FREE.types(Types::CREATURE).power_toughness(2, 2)],
);
static SANCTUARY_CARDS: CardTable = CardTable::new(&[&LAND, &BRAWLER, &SANCTUARY, &PLAIN]);

/// The color is chosen each time the Equipment moves onto a creature, and the last one counts. It is
/// not asked for a creature that the Equipment is on already or can't be attached to.
#[test]
fn an_equipment_chooses_a_color_only_as_it_becomes_attached() {
    let deck = &[
        (20, LAND.name),
        (2, BRAWLER.name),
        (2, SANCTUARY.name),
        (3, PLAIN.name),
    ];
    let mut g = Game::with(&SANCTUARY_CARDS, deck, Profile::EXACT);
    let me = g.me;
    let brawler = g.give(me, BRAWLER.name, Zone::Battlefield);
    let first = g.give(me, PLAIN.name, Zone::Battlefield);
    let second = g.give(me, PLAIN.name, Zone::Battlefield);
    let blade = g.give(me, SANCTUARY.name, Zone::Battlefield);
    let other = g.give(me, SANCTUARY.name, Zone::Battlefield);
    let colors = |g: &Game, slot| g.s.protection(g.s.permanent_at(slot).unwrap()).colors();
    let choose = |g: &mut Game, color: Colors| {
        let number = Colors::EACH.iter().position(|&each| each == color).unwrap();
        assert_eq!(g.current().player, me);
        g.pick(Opt::Number(u8::try_from(number).unwrap()));
    };

    equip(&mut g, blade, brawler);
    assert_eq!(g.current().kind, DecisionKind::Priority, "nothing to ask");

    equip(&mut g, blade, first);
    choose(&mut g, Colors::RED);
    assert_eq!(colors(&g, first), Colors::RED);
    equip(&mut g, blade, first);
    assert_eq!(g.current().kind, DecisionKind::Priority, "nothing to ask");
    assert_eq!(colors(&g, first), Colors::RED);

    // Each copy keeps its own color.
    equip(&mut g, other, first);
    choose(&mut g, Colors::GREEN);
    assert_eq!(colors(&g, first), Colors::RED.union(Colors::GREEN));

    equip(&mut g, blade, second);
    choose(&mut g, Colors::BLUE);
    assert_eq!(colors(&g, second), Colors::BLUE);
    assert_eq!(colors(&g, first), Colors::GREEN);
}
