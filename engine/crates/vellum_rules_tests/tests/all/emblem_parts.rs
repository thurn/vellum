//! An emblem's static ability with several parts, such as "Creatures you control have haste and
//! '{T}: ...'", which is one effect among the others of its layer ([CR 613.8a]).
//!
//! [CR 613.8a]: https://yawgatog.com/resources/magic-rules/#R6138a

use vellum_card::effect::build::{gain_life, get_emblem};
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Decklist, Profile};

/// "Creatures you control have haste and '{T}: You gain 1 life.'"
static EMBLEM: CardDef = card(
    "Test Hasty Emblem",
    &[Face::EMPTY
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::HASTE),
                Modification::grant(0),
            ],
        })])
        .grants(&[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))])],
);

static GIVER: CardDef = card(
    "Test Giver",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&get_emblem(you(), &EMBLEM))])],
)
.creating(&[&EMBLEM]);

/// "Creatures with haste lose all abilities."
static CALM: CardDef = card(
    "Test Calm",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::HASTE),
            ])),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &GIVER, &CALM]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (6, "Test Bear"),
    (2, "Test Giver"),
    (2, "Test Calm"),
];

/// Whether a Bear whose player gets the emblem has haste, and how many abilities it was granted,
/// with `older` on the battlefield before the emblem.
fn bear_after_emblem(older: Option<&str>) -> (bool, usize) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    if let Some(older) = older {
        g.give(me, older, Zone::Battlefield);
    }
    let emblem = g.t.index_named(EMBLEM.name).unwrap();
    g.s.add_emblem(me, emblem).unwrap();
    vellum_rules::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    let keywords = g.s.keywords(&g.t, bear);
    (
        keywords.0 & Keywords::HASTE.0 != 0,
        g.s.granted_abilities(&g.t, bear).count(),
    )
}

/// The removal depends on the emblem's effect, which gives the haste it asks for, so it waits for
/// the whole effect although it is older. Applied between the two parts, it would take the haste
/// and leave the activated ability.
#[test]
fn an_effect_that_depends_on_an_emblem_waits_for_both_of_its_parts() {
    assert_eq!(bear_after_emblem(None), (true, 1));
    assert_eq!(bear_after_emblem(Some(CALM.name)), (false, 0));
}
