//! Mana an effect offers to take as it resolves, as Azorius Aethermage and Eldrazi Obligator
//! say it.

use crate::prelude::*;
use crate::render::render_ability;

/// Azorius Aethermage's "you may pay {1}. If you do, draw a card." and a payment of
/// {1}{C}, as Eldrazi Obligator's.
#[test]
fn an_optional_payment_of_mana_renders_with_its_cost_and_if_you_do() {
    static DRAW: Effect = sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &draw(you(), 1)),
    ]);
    static GAIN: Effect = sequence(&[
        may_pay(you(), mana("{1}{C}")),
        if_then(if_you_do(), &gain_life(you(), 2)),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&DRAW)),
        "You may pay {1}. If you do, draw a card."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&GAIN)),
        "You may pay {1}{C}. If you do, you gain 2 life."
    );
}

/// "You may pay one or more {E}. If you do, ..." of a payment that only a positive number makes,
/// and "any amount of {E}" where the next instruction happens either way.
#[test]
fn a_payment_of_counters_that_must_be_positive_says_one_or_more() {
    static POSITIVE: Effect = sequence(&[
        add_player_counters(you(), CounterKind::Energy, 1),
        may_pay_positive_counters(you(), CounterKind::Energy),
        if_then(if_you_do(), &draw(you(), 1)),
    ]);
    static ANY: Effect = sequence(&[
        add_player_counters(you(), CounterKind::Energy, 1),
        may_pay_any_counters(you(), CounterKind::Energy),
        draw(you(), 1),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&POSITIVE)),
        "You get {E}, then you may pay one or more {E}. If you do, draw a card."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&ANY)),
        "You get {E}, then you may pay any amount of {E}. Draw a card."
    );
}

/// "You may pay {X}" of the mana value of the target it then returns calls that X before it names
/// the target. A payment for anything else says what X is.
#[test]
fn a_payment_of_the_targets_mana_value_is_named_x() {
    static PRICE: CostPart = CostPart::GenericFor(&Amount::ManaValue(target()));
    static OTHER: CostPart = CostPart::GenericFor(&Amount::ManaValue(Objects::This));
    static RETURNED: Effect = sequence(&[
        may_pay_cost(you(), Cost::part(&PRICE)),
        if_then(if_you_do(), &return_to_battlefield(target())),
    ]);
    static PRICED_BY_ITSELF: Effect = sequence(&[
        may_pay_cost(you(), Cost::part(&OTHER)),
        if_then(if_you_do(), &return_to_battlefield(target())),
    ]);
    static CARD: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[creature(), yours()]));
    assert_eq!(
        render_ability(&Ability::spell().target(&CARD).effect(&RETURNED)),
        "You may pay {X}. If you do, return target creature card with mana value X from your \
         graveyard to the battlefield."
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&CARD).effect(&PRICED_BY_ITSELF)),
        "You may pay {X}, where X is this spell's mana value. If you do, return target creature \
         card from your graveyard to the battlefield."
    );
}

/// "Spells you cast that target enchanted player cost {1} less to cast."
#[test]
fn a_reduction_names_the_enchanted_player_as_a_target() {
    static LESS: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::Targets {
            what: &Recipients::Players(Players::Enchanted),
            only: false,
        },
        SpellCost::Less(1),
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&LESS)),
        "Spells you cast that target enchanted player cost {1} less to cast."
    );
}

/// "This Equipment's equip ability costs {2} less to activate if it targets a colorless creature."
#[test]
fn an_equipment_names_the_targets_that_lower_its_own_equip_cost() {
    static LESS: RuleChange = RuleChange::ability_costs(
        Players::You,
        AbilityCost {
            sources: AbilitySources::Matching(Filter::OneOf(&Objects::This)),
            mana_abilities: false,
            less: 2,
            min_mana: 0,
            more: 0,
            only: CostedAbilities::Equip,
            targeting: Some(&Filter::All(&[creature(), Filter::Colorless])),
        },
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&LESS)),
        "This permanent's equip ability costs {2} less to activate if it targets a colorless \
         creature."
    );
}

/// "Equip abilities you activate that target a creature cost {1} less to activate for each +1/+1
/// counter on it."
#[test]
fn a_reduction_by_the_counters_on_the_target_names_it() {
    static LESS: RuleChange = RuleChange::ability_costs_less_by(
        Players::You,
        AbilityCost {
            sources: AbilitySources::Any,
            mana_abilities: false,
            less: 0,
            min_mana: 0,
            more: 0,
            only: CostedAbilities::Equip,
            targeting: Some(&creature()),
        },
        &crate::Amount::Counters(
            Objects::Target(crate::SpecIx::new(0)),
            crate::CounterKind::PlusOne,
        ),
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&LESS)),
        "Equip abilities you activate that target a creature cost {1} less to activate for each \
         +1/+1 counter on it."
    );
}

/// A sacrifice of one permanent of each of several kinds names each kind once.
#[test]
fn a_sacrifice_of_one_of_each_kind_lists_the_kinds() {
    static LANDS: &[CostPart] = &[CostPart::sacrifice_one_of_each(&[
        Filter::Subtype(Subtype::Swamp),
        Filter::Subtype(Subtype::Forest),
    ])];
    static THREE: &[CostPart] = &[CostPart::sacrifice_one_of_each(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Types(Types::LAND),
    ])];
    let cost = |parts| crate::render::render_cost(&Cost::of_parts(parts));
    assert_eq!(cost(LANDS), "Sacrifice a Swamp and a Forest");
    assert_eq!(cost(THREE), "Sacrifice an artifact, a creature, and a land");
}
