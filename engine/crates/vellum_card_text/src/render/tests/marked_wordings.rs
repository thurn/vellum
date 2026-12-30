//! The words a card records where Oracle says one thing two ways, each against the same
//! definition with no mark.

use crate::effect::build::{
    destroy, modify, permanents, return_to_hand, target, that_card_from_your_graveyard,
};
use crate::phrases::{creature_you_control, damage_times};
use crate::render::{render_ability, render_worded};
use crate::{
    Ability, Amount, Comparison, Condition, CounterKind, DamageMatch, Duration, Filter, Keywords,
    Modification, Objects, Players, Replacement, Trigger, Types, Wording,
};

#[test]
fn a_group_is_spoken_of_one_at_a_time_only_where_the_card_says_each() {
    static GONE: crate::Effect = destroy(permanents(creature_you_control()));
    let ability = Ability::spell().effect(&GONE);
    assert_eq!(
        render_ability(&ability),
        "Destroy all creatures you control."
    );
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_each()),
        "Destroy each creature you control."
    );
}

#[test]
fn a_group_compared_with_a_targets_power_is_said_together() {
    static GONE: crate::Effect = destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::stat(
            crate::Stat::Power,
            Comparison::MoreThan,
            crate::StatValue::Amount(&Amount::Power(target())),
        ),
    ])));
    static ONE: crate::TargetSpec = crate::TargetSpec::creature();
    let ability = Ability::spell().target(&ONE).effect(&GONE);
    assert_eq!(
        render_ability(&ability),
        "Destroy all creatures with power greater than target creature's power."
    );
}

#[test]
fn a_restricted_group_gains_a_keyword_one_at_a_time_where_the_card_says_each() {
    static FLY: crate::Effect = modify(
        permanents(creature_you_control()),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    );
    let ability = Ability::spell().effect(&FLY);
    assert_eq!(
        render_ability(&ability),
        "Creatures you control gain flying until end of turn."
    );
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_each()),
        "Each creature you control gains flying until end of turn."
    );
}

#[test]
fn a_returned_card_goes_to_its_owner_or_to_you() {
    static BACK: crate::Effect = return_to_hand(that_card_from_your_graveyard());
    let ability = Ability::triggered(&Trigger::DIES).effect(&BACK);
    assert_eq!(
        render_ability(&ability),
        "When this permanent dies, return it to its owner's hand."
    );
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_your_hand()),
        "When this permanent dies, return it to your hand."
    );
}

#[test]
fn doubled_damage_is_an_instruction_or_a_condition() {
    const YOURS: DamageMatch = DamageMatch {
        source: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        to: None,
        combat: None,
    };
    static DOUBLED: Replacement = damage_times(&YOURS, 2);
    let ability = Ability::replacing(&DOUBLED);
    assert!(render_ability(&ability).starts_with("If a creature you control would deal damage"));
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_double_all()),
        "Double all damage that creatures you control would deal."
    );
}

/// The time of a delayed ability is said before what it does, or after it where the card marks so.
#[test]
fn a_delayed_ability_says_its_time_first_or_last() {
    static MANA: crate::Effect = crate::effect::build::add_mana_of_kind(
        crate::effect::build::you(),
        crate::ManaColor::Colorless,
        Amount::Fixed(2),
    );
    static LATER: Trigger = Trigger::main_phase(Players::You).next();
    const SPELL: Ability = Ability::spell().effect(&crate::effect::build::delay(1));
    static ABILITIES: &[Ability] = &[SPELL, Ability::triggered(&LATER).effect(&MANA)];
    static TIME_FIRST: crate::CardDef = crate::card(
        "Test Time First",
        &[crate::Face::EMPTY.abilities(ABILITIES)],
    );
    static TIME_LAST: crate::CardDef = crate::card(
        "Test Time Last",
        &[crate::Face::EMPTY
            .abilities(ABILITIES)
            .wordings(&[Wording::of(1).says_time_last()])],
    );
    assert_eq!(
        crate::render::render(&TIME_FIRST),
        "At the beginning of your next main phase, add {C}{C}."
    );
    assert_eq!(
        crate::render::render(&TIME_LAST),
        "Add {C}{C} at the beginning of your next main phase."
    );
}

const HAD: crate::Condition =
    crate::Condition::Is(crate::Objects::TriggeredOn, Filter::WithCounter(None));

#[test]
fn a_counter_of_any_kind_is_one_or_several() {
    static GAIN: crate::Effect = crate::effect::build::gain_life(crate::effect::build::you(), 2);
    let ability = Ability::triggered(&Trigger::DIES)
        .only_if(&HAD)
        .effect(&GAIN);
    assert!(render_ability(&ability).contains("if it had counters on it"));
    let marked = render_worded(&ability, Wording::of(0).says_a_counter());
    assert!(marked.contains("if it had a counter on it"));
}

/// Yuna, Grand Summoner's "if it had one or more counters on it, you may put that number of +1/+1
/// counters on target creature": the condition and the effect count the same counters.
#[test]
fn an_effect_puts_the_number_of_counters_its_condition_asked_about() {
    const COUNTERS: Amount = Amount::AllCounters(&Objects::TriggeredOn);
    static PUT: crate::Effect = crate::Effect::AddCounters {
        objects: Objects::This,
        kind: CounterKind::PlusOne,
        count: COUNTERS,
    };
    let ability = Ability::triggered(&Trigger::DIES).effect(&PUT);
    assert!(render_ability(&ability).contains("equal to the number of counters on"));
    let ability = ability.only_if(&Condition::Compare(
        COUNTERS,
        Comparison::AtLeast,
        Amount::Fixed(1),
    ));
    let said = render_ability(&ability);
    assert!(
        said.contains("if it had one or more counters on it, put that number of +1/+1 counters")
    );
}

/// Lux Artillery's "if there are thirty or more counters among artifacts and creatures you
/// control": the number is a word.
#[test]
fn a_large_total_of_counters_is_written_in_words() {
    const AMONG: Objects = permanents(creature_you_control());
    static GAIN: crate::Effect = crate::effect::build::gain_life(crate::effect::build::you(), 2);
    let ability = Ability::triggered(&Trigger::DIES)
        .only_if(
            &const {
                Condition::Compare(
                    Amount::AllCounters(&AMONG),
                    Comparison::AtLeast,
                    Amount::Fixed(30),
                )
            },
        )
        .effect(&GAIN);
    assert!(
        render_ability(&ability)
            .contains("if there are thirty or more counters among creatures you control")
    );
}

#[test]
fn the_card_a_permanent_became_is_put_or_returned() {
    static TAKEN: crate::PutOnto =
        crate::effect::build::onto_battlefield_under(that_card_from_your_graveyard(), Players::You);
    static TAKE: crate::Effect = crate::effect::build::put_onto_battlefield(&TAKEN);
    let ability = Ability::triggered(&Trigger::DIES).effect(&TAKE);
    assert_eq!(
        render_ability(&ability),
        "When this permanent dies, return it to the battlefield under your control."
    );
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_put_onto()),
        "When this permanent dies, put it onto the battlefield under your control."
    );
}

/// Omo, Queen of Vesuva's trigger, which puts a counter on each of two targets at once, and its static ability on lands.
#[test]
fn counters_on_two_targets_and_what_they_mark_are_spoken_of_one_at_a_time() {
    use crate::effect::build::{add_counters_to_both, nth_target, target};
    use crate::target::{TargetKind, TargetSpec};

    static MARKS: crate::Effect =
        add_counters_to_both(target(), nth_target(1), CounterKind::Everything, 1);
    static TARGETS: [TargetSpec; 2] = [
        TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
    ];
    static MARKED: crate::LayerSpec = crate::LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::WithCounter(Some(CounterKind::Everything)),
        ])),
        condition: None,
        modifications: &[Modification::AddEveryLandType],
    };
    let marks = Ability::spell().targeting(&TARGETS).effect(&MARKS);
    assert_eq!(
        render_worded(&marks, Wording::of(0).says_each()),
        "Put an everything counter on each of up to one target land and up to one target creature."
    );
    assert_eq!(
        render_worded(
            &Ability::static_ability(&MARKED),
            Wording::of(0).says_each()
        ),
        "Each land with an everything counter on it is every land type in addition to its other \
         types."
    );
}

#[test]
fn counters_are_among_permanents_only_where_the_card_says_among() {
    const COUNT: &Amount =
        &Amount::Counters(permanents(Filter::Whose(&Players::You)), CounterKind::Quest);
    static RAISED: crate::LayerSpec = crate::LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::pt_by(COUNT, COUNT, crate::PtSigns::Plus)],
    };
    let ability = Ability::static_ability(&RAISED);
    let among = "+1/+1 for each quest counter among permanents you control.";
    assert!(!render_ability(&ability).contains("among"));
    let said = render_worded(&ability, Wording::of(0).says_among());
    assert!(said.ends_with(among), "{said}");
}

#[test]
fn others_of_either_subtype_are_said_one_at_a_time_where_the_card_says_each() {
    use crate::prelude::Subtype;

    static OTHERS: Objects = permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Zombie),
            Filter::Subtype(Subtype::Mutant),
        ]),
    ]));
    static RAISED: crate::LayerSpec = crate::LayerSpec {
        affected: Objects::Other(&OTHERS),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    };
    let ability = Ability::static_ability(&RAISED);
    assert!(render_ability(&ability).starts_with("Other "));
    let said = render_worded(&ability, Wording::of(0).says_each());
    assert!(
        said.starts_with("Each other creature you control that's a Zombie or a Mutant gets +1/+1"),
        "{said}"
    );
}

#[test]
fn a_later_draw_is_additional_only_where_the_card_says_so() {
    static DRAWS: crate::Effect = crate::effect::build::sequence(&[
        crate::effect::build::draw(crate::effect::build::you(), 1),
        crate::Effect::Draw {
            player: crate::effect::build::you(),
            count: Amount::Counters(Objects::This, CounterKind::Quest),
        },
    ]);
    let ability = Ability::spell().effect(&DRAWS);
    let unmarked = render_worded(&ability, Wording::of(0));
    let marked = render_worded(&ability, Wording::of(0).says_additional_card());
    assert!(!unmarked.contains("additional"), "{unmarked}");
    assert_eq!(
        marked,
        unmarked.replace("Draw a card for each", "Draw an additional card for each")
    );
}

#[test]
fn a_union_of_a_card_type_and_a_subtype_is_thats_only_where_the_card_says_each() {
    static SAFE: crate::Effect = modify(
        permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Subtype(crate::Subtype::Human),
            ]),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        Duration::EndOfTurn,
    );
    let ability = Ability::spell().effect(&SAFE);
    let unmarked = render_ability(&ability);
    assert!(!unmarked.contains("that's"), "{unmarked}");
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_each()),
        "Each creature you control that's an artifact or Human gains indestructible until end \
         of turn."
    );
}

#[test]
fn what_a_targeted_player_sacrificed_is_that_creature() {
    static THEIRS: crate::Effect = crate::effect::build::sequence(&[
        crate::effect::build::sacrifice_chosen(
            crate::effect::build::target_player(),
            Filter::Types(Types::CREATURE),
            1,
        ),
        crate::Effect::GainLife {
            player: crate::effect::build::you(),
            amount: Amount::Toughness(Objects::Sacrificed),
        },
    ]);
    static PLAYER: crate::TargetSpec = crate::TargetSpec::player();
    let theirs = render_ability(&Ability::spell().target(&PLAYER).effect(&THEIRS));
    assert!(theirs.contains("that creature's toughness"), "{theirs}");
}
