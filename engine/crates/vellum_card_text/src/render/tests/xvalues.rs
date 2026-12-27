//! Numbers read from X and from the battlefield, and a printed mana cost, in Oracle wording.

use crate::prelude::{
    Ability, Amount, CounterKind, Filter, Found, LayerSpec, ManaCost, Modification, Objects,
    Players, Replacement, TargetKind, TargetSpec, Trigger, Types, Zone, exile_until_this_leaves,
    return_to_hand, search, target, you,
};
use crate::render::render_ability;

/// Chalice of the Void's first ability.
#[test]
fn x_counters_render_as_x() {
    static CHALICE: Ability = Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::Charge,
        &Amount::X,
    ));
    assert_eq!(
        render_ability(&CHALICE),
        "This permanent enters with X charge counters on it."
    );
}

/// "Up to X target": Kozilek's Command's and Comet Storm's shape.
#[test]
fn up_to_x_targets_render_as_x() {
    static TARGETS: [TargetSpec; 1] = [TargetSpec::up_to_x(
        TargetKind::Permanent,
        Filter::Types(Types::CREATURE),
    )];
    static SPELL: Ability = Ability::spell()
        .targeting(&TARGETS)
        .effect(&return_to_hand(target()));
    assert_eq!(
        render_ability(&SPELL),
        "Return up to X target creatures to their owners' hands."
    );
}

/// The Construct token's ability.
#[test]
fn plus_one_for_each_renders_its_count() {
    static ARTIFACTS: Amount = Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    });
    static CONSTRUCT: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::plus_pt_by(&ARTIFACTS, &ARTIFACTS)],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&CONSTRUCT)),
        "This permanent gets +1/+1 for each artifact you control."
    );
}

/// Urza's Saga's chapter III search.
#[test]
fn a_printed_mana_cost_renders_as_its_symbols() {
    static SEARCH: Ability = Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::ManaCostIs(&[ManaCost::NONE, ManaCost::generic(1)]),
        ]),
        Found::OntoBattlefield,
    ));
    assert_eq!(
        render_ability(&SEARCH),
        "Search your library for an artifact card with mana cost {0} or {1}, put it onto the \
         battlefield, then shuffle."
    );
}

/// A search prompt names its filter with the announced X, as Arena's reads "Search for a green
/// creature card with mana value 3 or less." after Green Sun's Zenith is cast for 3
/// (`Qrd11-wXZrk 20:44.5`); the card's own text keeps the letter.
#[test]
fn a_prompt_names_x_as_its_announced_value() {
    use crate::prelude::Colors;
    use crate::render::{render_card_filter, render_card_filter_with_x};
    static ALL: [Filter; 3] = [
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::GREEN),
        crate::prelude::mana_value_at_most_x(),
    ];
    let filter = Filter::All(&ALL);
    let words = crate::Words::NONE;
    assert_eq!(
        render_card_filter(filter, &words),
        "a green creature card with mana value X or less"
    );
    assert_eq!(
        render_card_filter_with_x(filter, &words, Some(3)),
        "a green creature card with mana value 3 or less"
    );
}

/// "Up to that many target": Seasoned Cryomancer's reflexive ability, and its target prompt,
/// which names the number the ability carries in figures as Arena's "Target up to 2
/// creatures." does.
#[test]
fn up_to_that_many_targets_render_as_that_many() {
    static TARGETS: [TargetSpec; 1] = [TargetSpec::up_to_carried(
        TargetKind::Permanent,
        Filter::Types(Types::CREATURE),
    )];
    static SPELL: Ability = Ability::spell()
        .targeting(&TARGETS)
        .effect(&return_to_hand(target()));
    assert_eq!(
        render_ability(&SPELL),
        "Return up to that many target creatures to their owners' hands."
    );
    let prompt =
        |n| crate::render::render_divided_recipients(TARGETS[0], n, &crate::Words::NONE, false);
    assert_eq!(prompt(2), "up to 2 creatures");
    assert_eq!(prompt(1), "up to one creature");
}

/// A target prompt names the limit its spec has, and says "any number of" only for a spec with
/// none.
#[test]
fn a_target_prompt_names_a_fixed_limit() {
    let prompt = |spec: TargetSpec, most| {
        crate::render::render_divided_recipients(spec, most, &crate::Words::NONE, false)
    };
    let creatures =
        |count| TargetSpec::up_to(count, TargetKind::Permanent, Filter::Types(Types::CREATURE));
    assert_eq!(prompt(creatures(2), 2), "up to two creatures");
    assert_eq!(prompt(creatures(3), 3), "up to three creatures");
    assert_eq!(
        prompt(creatures(u8::MAX), u8::MAX),
        "any number of creatures"
    );
    assert_eq!(prompt(creatures(2).range(1, 2), 2), "one or two creatures");
    assert_eq!(
        prompt(TargetSpec::any_target().range(0, 2), 2),
        "up to two targets"
    );
    let up_to_x = TargetSpec::up_to_x(TargetKind::Permanent, Filter::Types(Types::CREATURE));
    assert_eq!(prompt(up_to_x, 3), "up to 3 creatures");
}

/// The target prompt for an exact number of targets that must share a creature type, as Secret
/// Tunnel's "Two target creatures you control that share a creature type" asks for.
#[test]
fn an_exact_number_of_targets_is_not_offered_as_a_range() {
    let target = TargetSpec::exactly(2, TargetKind::Permanent, Filter::Types(Types::CREATURE))
        .sharing(crate::Quality::CreatureType);
    assert_eq!(
        crate::render::render_divided_recipients(target, 2, &crate::Words::NONE, false),
        "two creatures that share a creature type"
    );
    let each = TargetSpec::permanent(Filter::Any).one_for_each_player();
    assert_eq!(
        crate::render::render_divided_recipients(each, 3, &crate::Words::NONE, true),
        "three target permanents"
    );
}

/// A target for each counter that a permanent entered with, which Quarantine Field counts out.
#[test]
fn a_target_for_each_counter_renders_as_up_to_one() {
    static FIELD: Ability =
        Ability::triggered(&const { Trigger::enters_counting(CounterKind::Isolation) })
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&exile_until_this_leaves(target()));
    assert_eq!(
        render_ability(&FIELD),
        "When this permanent enters, for each isolation counter on it, exile up to one target \
         artifact until this permanent leaves the battlefield."
    );
}
