//! Planeswalkers that stay with 0 loyalty ([`PermanentRule::SurvivesZeroLoyalty`]), and those that
//! are also creatures, which still die of their damage (see CR 704.5g).

use vellum_card::definition::card;
use vellum_card::effect::build::{gain_life, permanents, you};
use vellum_card::{
    Ability, CardDef, Cost, Face, Filter, Governed, ObjectAbility, PermanentRule, Players,
    RuleChange, Types, When,
};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const WALKER: Face = Face {
    types: Types::PLANESWALKER,
    loyalty: Some(2),
    has_mana_cost: true,
    abilities: &[Ability::loyalty(-2).effect(&gain_life(you(), 1))],
    ..Face::EMPTY
};
static JACE: CardDef = card("Test Jace", &[WALKER]);
static AVATAR: CardDef = card(
    "Test Avatar",
    &[Face {
        types: Types::PLANESWALKER.union(Types::CREATURE),
        power: Some(3),
        toughness: Some(3),
        ..WALKER
    }],
);
/// "Planeswalkers you control aren't put into their owners' graveyards for having 0 loyalty. {0}:
/// You gain 1 life."
static LURKER: CardDef = card(
    "Test Lurker",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::OfPermanents {
                    permanents: permanents(Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::You),
                    ])),
                    rule: PermanentRule::SurvivesZeroLoyalty,
                },
                when: When::AsUsual,
            }),
            Ability::activated(Cost::NONE).effect(&gain_life(you(), 1)),
        ],
        ..Face::EMPTY
    }],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &JACE, &AVATAR, &LURKER]);
const DECK: &Decklist = &[
    (9, LAND.name),
    (1, JACE.name),
    (1, AVATAR.name),
    (2, LURKER.name),
];

/// Where `walker` is once I took its last two loyalty counters off, with a Lurker of mine, or of
/// the other player.
fn spent(walker: &str, mine: bool) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let lurkers = if mine { g.me } else { g.them };
    g.give(lurkers, LURKER.name, Zone::Battlefield);
    let walker = g.give(g.me, walker, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: walker,
        ability: ObjectAbility::own(0),
    });
    g.decide();
    (g, walker)
}

#[test]
fn only_the_planeswalkers_of_the_player_with_the_rule_stay() {
    let (g, jace) = spent(JACE.name, true);
    assert_eq!(g.s.object(jace).zone(), Zone::Battlefield);
    let (g, jace) = spent(JACE.name, false);
    assert_eq!(g.s.object(jace).zone(), Zone::Graveyard);
}

#[test]
fn one_that_is_a_creature_stays_until_it_has_lethal_damage() {
    let (mut g, avatar) = spent(AVATAR.name, true);
    assert_eq!(g.s.object(avatar).zone(), Zone::Battlefield);
    let object = g.s.object_ref(avatar);
    let permanent = g.s.permanent(object).unwrap();
    let _ = g.s.mark_damage(object, permanent, 3, false).unwrap();
    g.pass_both();
    g.decide();
    assert_eq!(g.s.object(avatar).zone(), Zone::Graveyard);
}
