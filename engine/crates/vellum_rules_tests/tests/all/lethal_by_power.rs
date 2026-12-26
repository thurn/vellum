//! Lethal damage told by power ([`PermanentRule::LethalDamageByPower`]) where one step resolves many
//! copies of an ability that deals damage: it stops once a creature is dealt lethal damage, so that
//! state-based actions are checked before the next copy resolves (see CR 117.5).

use vellum_card::definition::Shape;
use vellum_card::effect::build::{gain_life, permanents, you};
use vellum_card::{
    Ability, Amount, CardDef, Cost, Effect, Face, Filter, Governed, ManaCost, PermanentRule,
    Players, Recipients, RuleChange, Subject, Trigger, TriggerEvent, Types, When,
};
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::state::Zone;

use super::LAND;
use super::batched_triggers::{
    SOLDIER_TOKEN, create_tokens_via_rules, large_game_of, pass_priority, put_card, slots_by_name,
};
use crate::facade::{CardTable, Decklist, Seat};

const YOUR_CREATURES: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

const fn permanent(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: Shape::Single,
        faces,
        tokens: &[],
    }
}

/// "Lethal damage dealt to creatures you control is determined by their power rather than their
/// toughness."
static BY_POWER: CardDef = permanent(
    "Test Lethal By Power",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: permanents(YOUR_CREATURES),
                rule: PermanentRule::LethalDamageByPower,
            },
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static TURTLE: CardDef = permanent(
    "Test Turtle",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(5),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever a creature you control enters, this deals 1 damage to each creature your opponents
/// control." and "{0}: You gain 1 life.", so that its player gets priority between resolutions.
static PINGER: CardDef = permanent(
    "Test Entry Pinger",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&Trigger::of(
                TriggerEvent::Enters,
                Subject::A(YOUR_CREATURES),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                amount: Amount::Fixed(1),
            }),
            Ability::activated(Cost::of(ManaCost::generic(0), &[])).effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static MAKER: CardDef = CardDef {
    tokens: &[&SOLDIER_TOKEN],
    ..permanent(
        "Test Soldier Maker",
        &[Face {
            types: Types::SORCERY,
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    )
};

static CARDS: CardTable =
    CardTable::new(&[&LAND, &SOLDIER_TOKEN, &BY_POWER, &TURTLE, &PINGER, &MAKER]);

const DECK: &Decklist = &[
    (40, "Test Land"),
    (2, "Test Lethal By Power"),
    (2, "Test Turtle"),
    (2, "Test Entry Pinger"),
    (2, "Test Soldier Maker"),
];

/// How many copies of ten are left once the 2/5 has died, with and without the rule.
fn left_after_death(by_power: bool) -> u64 {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let (p0, p1) = (Seat::P0, Seat::P1);
    if by_power {
        put_card(&t, &mut s, p1, &BY_POWER, Zone::Battlefield);
    }
    put_card(&t, &mut s, p1, &TURTLE, Zone::Battlefield);
    put_card(&t, &mut s, p0, &PINGER, Zone::Battlefield);
    create_tokens_via_rules(&t, &mut s, p0, &SOLDIER_TOKEN, 10);
    while slots_by_name(&t, &s, TURTLE.name) > 0 {
        let _ = pass_priority(&t, &mut s);
    }
    s.stack().iter().map(|entry| entry.batch.count()).sum()
}

#[test]
fn a_batch_of_damage_stops_when_the_damage_reaches_the_power() {
    assert_eq!(left_after_death(false), 5);
    assert_eq!(left_after_death(true), 8);
}
