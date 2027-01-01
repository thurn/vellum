//! "Other creatures you control have [ability]", and other grants and loans through a filter that
//! reads the permanent with the ability, so the layers and the reference must agree on which
//! permanent that is
//! ([CR 613.1f]): "Layer 6: Ability-adding effects, keyword counters, ability-removing effects,
//! and effects that say an object can't have an ability are applied."
//!
//! [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f

use vellum_card::effect::build::{draw, you};
use vellum_card::prelude::card;
use vellum_card::{
    ChosenKind, Colors, CombatSide, Cost, Lends, Lent, LentFrom, Objects, Replacement,
    Types as CardTypes,
};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::card::{Ability, CardDef, Face, LayerSpec, Modification, Types};
use crate::facade::filter::Filter;
use crate::facade::replacement::event::Sink;
use crate::facade::state::TurnStep;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile, continuous::layers, reference};
use vellum_kernel::chosen::ChosenValue;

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

/// "Attached to this creature, blocking it, or of the chosen color": each reads the permanent
/// with the ability.
const ITS_OWN: Filter = Filter::AnyOf(&[
    Filter::AttachedTo(&Objects::This),
    Filter::InCombatWith(CombatSide::Blocking, &Objects::This),
    Filter::Chosen(ChosenKind::Color),
]);

/// "As this creature enters, choose a color."
const CHOOSE: Ability = Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color));

/// "Creatures attached to this creature, blocking it, or of the chosen color have
/// '{T}: Draw a card.'"
static CAPTAIN_FACE: Face = chooser(&[
    CHOOSE,
    Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), ITS_OWN]),
        },
        condition: None,
        modifications: &[Modification::grant(0)],
    }),
]);

/// "This creature has all activated abilities of creatures that are attached to it or of the
/// chosen color." A loan's filter can't ask what blocks the creature.
static MIMIC_FACE: Face = chooser(&[
    CHOOSE,
    Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::Lend(&Lent {
            from: LentFrom::Battlefield(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[
                    Filter::AttachedTo(&Objects::This),
                    Filter::Chosen(ChosenKind::Color),
                ]),
            ])),
            which: Lends::Activated,
        })],
    }),
]);

static CAPTAIN: CardDef = card("Test Captain", std::slice::from_ref(&CAPTAIN_FACE));
static MIMIC: CardDef = card("Test Mimic", std::slice::from_ref(&MIMIC_FACE));

const fn chooser(abilities: &'static [Ability]) -> Face {
    Face {
        types: CardTypes::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities,
        grants: &TAP_TO_DRAW,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// A white creature with "{T}: Draw a card." of its own, to lend.
static TAPPER: CardDef = card("Test Tapper", std::slice::from_ref(&TAPPER_FACE));
static TAPPER_FACE: Face = Face {
    colors: Colors::WHITE,
    abilities: &TAP_TO_DRAW,
    ..chooser(&[])
};

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &LORD, &CAPTAIN, &MIMIC, &TAPPER]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (8, "Test Bear"),
    (4, "Test Lord"),
    (4, "Test Captain"),
    (4, "Test Mimic"),
    (4, "Test Tapper"),
];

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

/// Puts `source` onto the battlefield with one white creature attached to it, one blocking it
/// and one doing neither, having chosen white if `white`. Returns how many abilities the source
/// and each of the three have, once the layers agree with the reference.
fn each_part_reads(source: &'static str, white: bool) -> [usize; 4] {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let from = g.give(me, source, Zone::Battlefield);
    let attached = g.give(me, "Test Tapper", Zone::Battlefield);
    let blocker = g.give(them, "Test Tapper", Zone::Battlefield);
    let neither = g.give(them, "Test Tapper", Zone::Battlefield);
    if white {
        g.s.choose_anew(from, ChosenValue::Color(Colors::WHITE))
            .unwrap();
    }

    g.s.board().attach(attached, from);
    g.at(me, TurnStep::DeclareBlockers);
    let attacking = g.s.permanent_at(from).unwrap();
    g.s.declare_attacker(attacking, them);
    let blocking = g.s.permanent_at(blocker).unwrap();
    g.s.declare_blocker(blocking);
    g.s.block(blocking, attacking).unwrap();

    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    reference::check_references(&g.s, &g.t).unwrap();
    [from, attached, blocker, neither].map(|slot| g.s.abilities(&g.t, slot).count())
}

#[test]
fn a_grant_through_a_filter_that_reads_the_source_agrees_with_the_reference() {
    // The source has its two abilities, and each tapper its own and perhaps the granted one.
    assert_eq!(each_part_reads("Test Captain", false), [2, 2, 2, 1]);
    assert_eq!(each_part_reads("Test Captain", true), [2, 2, 2, 2]);
}

#[test]
fn a_loan_through_a_filter_that_reads_the_source_agrees_with_the_reference() {
    // The source has its two abilities, and one lent by each tapper it reads.
    assert_eq!(each_part_reads("Test Mimic", false), [3, 1, 1, 1]);
    assert_eq!(each_part_reads("Test Mimic", true), [5, 1, 1, 1]);
}
