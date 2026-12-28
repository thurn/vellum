//! Glacial Chasm's and Mystic Remora's abilities, and an "unless" of life, against their Oracle
//! text.

use super::{one_face, render};
use crate::mana;
use crate::prelude::{
    Ability, CardDef, Cost, CostPart, Effect, Face, Filter, Governed, Objects, Players,
    Replacement, RuleChange, Trigger, TurnStep, Types, When, Zone, creature_you_control, sacrifice,
    this, you,
};

/// Mystic Remora's first ability: a mana cost follows the keyword after a space.
#[test]
fn cumulative_upkeep_of_mana_renders_its_cost_and_reminder() {
    static REMORA: CardDef = one_face(
        "Test Remora",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{1}")))])],
    );
    assert_eq!(
        render(&REMORA),
        "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this \
         permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
    );
    assert!(REMORA.front().abilities[0].is_cumulative_upkeep());
}

/// Arctic Nishoba's, Cover of Winter's, Phyrexian Soulgorger's and Vexing Sphinx's costs.
#[test]
fn cumulative_upkeep_says_a_choice_of_colors_snow_mana_and_costs_paid_with_objects() {
    const SACRIFICE: Cost = Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]);
    static EACH: CardDef = one_face(
        "Test Upkeeps",
        &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
            Ability::cumulative_upkeep(Cost::mana(mana("{G/W}"))),
            Ability::cumulative_upkeep(Cost::mana(mana("{S}"))),
            Ability::cumulative_upkeep(SACRIFICE),
            Ability::cumulative_upkeep(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        ])],
    );
    let text = render(&EACH);
    let said: Vec<&str> = (text.lines())
        .map(|line| line.split(" (").next().unwrap())
        .collect();
    assert_eq!(
        said,
        [
            "Cumulative upkeep {G} or {W}",
            "Cumulative upkeep {S}",
            "Cumulative upkeep\u{2014}Sacrifice a creature.",
            "Cumulative upkeep\u{2014}Discard a card.",
        ]
    );
    assert!(text.contains("{S} can be paid with one mana from a snow source.)"));
}

/// Glacial Chasm, but for its enters trigger: a cost of life follows a dash as a sentence,
/// and its two statics.
#[test]
fn glacial_chasms_abilities_render_as_oracle_text() {
    static CANT_ATTACK: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::All {
            zone: Zone::Battlefield,
            filter: creature_you_control(),
        }),
        when: When::Never,
    };
    static CHASM: CardDef = one_face(
        "Test Chasm",
        &[Face::EMPTY.types(Types::LAND).abilities(&[
            Ability::cumulative_upkeep(Cost::part(&CostPart::Life(2))),
            Ability::rule_change(&CANT_ATTACK),
            Ability::replacing(&Replacement::prevents_damage_to(Players::You)),
        ])],
    );
    assert_eq!(
        render(&CHASM),
        "Cumulative upkeep\u{2014}Pay 2 life. (At the beginning of your upkeep, put an age \
         counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age \
         counter on it.)\nCreatures you control can't attack.\nPrevent all damage that would be \
         dealt to you."
    );
}

/// An "unless" whose cost is life.
#[test]
fn an_unless_of_life_renders_the_life() {
    static TITHE: CardDef = one_face(
        "Test Tithe",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &Effect::Unless {
                        effect: &sacrifice(this()),
                        player: you(),
                        cost: Cost::part(&CostPart::Life(4)),
                    },
                ),
            ])],
    );
    assert_eq!(
        render(&TITHE),
        "At the beginning of your upkeep, sacrifice this enchantment unless you pay 4 life."
    );
}
