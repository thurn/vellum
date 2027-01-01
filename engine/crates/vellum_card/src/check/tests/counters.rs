//! What an instruction that puts counters, a prevention shield with a "when damage is prevented
//! this way" and a "for each color" need of their face.

use super::checked;
use crate::DamageInstruction;
use crate::ability::Ability;
use crate::characteristics::Colors;
use crate::check::{Checked, Malformed};
use crate::continuous::{ChosenKind, Replacement};
use crate::counter::CounterKind;
use crate::definition::{CardDef, Face, Shape};
use crate::effect::build::{
    add_counters, choose, counters_for_prevented, deals_prevented_damage, draw, for_each_color,
    gain_prevented_life, prevent_all_damage_by, prevent_all_damage_from, prevent_damage,
    prevent_damage_by_target_then, prevent_next_amount_then, prevent_next_damage_then,
    prevent_next_to_target_then, prevent_next_to_you_and_damage_controller, put_onto_battlefield,
    sequence, target, those, you,
};
use crate::effect::{
    Amount, Effect, Objects, Players, PreventSide, Prevention, PutOnto, Recipients,
};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::SpecIx;
use crate::prompt::{Prompt, Purpose};
use crate::target::TargetSpec;
use crate::trigger::Trigger;

static DECAY: Effect = add_counters(target(), CounterKind::Decayed, 1);

/// What the check says of a face that puts a decayed counter and grants `grants`.
fn decaying(grants: &'static [Ability]) -> Checked {
    static ABILITIES: [Ability; 2] = [
        Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&DECAY),
        Ability::decayed_sacrifice(),
    ];
    let face: &'static Face = Box::leak(Box::new(Face::EMPTY.abilities(&ABILITIES).grants(grants)));
    CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
    .check()
}

#[test]
fn a_decayed_counter_needs_the_ability_it_gives() {
    const DECAYED: &[Ability] = &[Ability::decayed(1)];
    const EXALTED: &[Ability] = &[Ability::exalted()];
    assert_eq!(decaying(DECAYED), Ok(()));
    assert_eq!(decaying(EXALTED), Err(Malformed::DecayedCounter));
    assert_eq!(decaying(&[]), Err(Malformed::DecayedCounter));
}

const fn returned(counters: &'static [(CounterKind, Amount)]) -> PutOnto {
    PutOnto {
        objects: target(),
        under: None,
        tapped: false,
        linked: false,
        attacking: None,
        counters,
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }
}

#[test]
fn a_permanent_enters_with_each_kind_of_counter_once() {
    use CounterKind::{Flying, Haste, Hexproof, Lifelink};
    static THREE: PutOnto = returned(&[
        (Flying, Amount::Fixed(1)),
        (Haste, Amount::Fixed(1)),
        (Hexproof, Amount::Fixed(2)),
    ]);
    static FOUR: PutOnto = returned(&[
        (Flying, Amount::Fixed(1)),
        (Haste, Amount::Fixed(1)),
        (Hexproof, Amount::Fixed(1)),
        (Lifelink, Amount::Fixed(1)),
    ]);
    static TWICE: PutOnto = returned(&[(Flying, Amount::Fixed(1)), (Flying, Amount::Fixed(1))]);
    static NONE_IF: PutOnto = PutOnto {
        counters_if: Some(crate::Types::CREATURE),
        ..returned(&[])
    };
    static ONE_IF: PutOnto = PutOnto {
        counters_if: Some(crate::Types::CREATURE),
        ..returned(&[(Flying, Amount::Fixed(1))])
    };
    const CARD: &[TargetSpec] = &[TargetSpec::graveyard_card(Filter::Any)];
    const fn spell(effect: &'static Effect) -> [Ability; 1] {
        [Ability::spell().targeting(CARD).effect(effect)]
    }
    static PUT_THREE: [Ability; 1] = spell(&put_onto_battlefield(&THREE));
    static PUT_FOUR: [Ability; 1] = spell(&put_onto_battlefield(&FOUR));
    static PUT_TWICE: [Ability; 1] = spell(&put_onto_battlefield(&TWICE));
    static PUT_NONE_IF: [Ability; 1] = spell(&put_onto_battlefield(&NONE_IF));
    static PUT_ONE_IF: [Ability; 1] = spell(&put_onto_battlefield(&ONE_IF));
    assert_eq!(checked(&PUT_THREE), Ok(()));
    assert_eq!(checked(&PUT_ONE_IF), Ok(()));
    assert_eq!(checked(&PUT_NONE_IF), Err(Malformed::ArrivalCounters));
    assert_eq!(checked(&PUT_FOUR), Err(Malformed::ArrivalCounters));
    assert_eq!(checked(&PUT_TWICE), Err(Malformed::ArrivalCounters));
}

#[test]
fn a_prevention_rider_names_a_reflexive_ability() {
    const SHIELD: Ability = Ability::spell().effect(&prevent_next_damage_then(&Filter::Any, 1));
    const REFLEXIVE: &[Ability] = &[
        SHIELD,
        Ability::triggered(&Trigger::REFLEXIVE).effect(&draw(you(), 1)),
    ];
    const ENTERS: &[Ability] = &[
        SHIELD,
        Ability::triggered(&Trigger::ENTERS).effect(&draw(you(), 1)),
    ];
    assert_eq!(checked(REFLEXIVE), Ok(()));
    assert_eq!(checked(ENTERS), Err(Malformed::PreventionRider));
    assert_eq!(checked(&[SHIELD]), Err(Malformed::PreventionRider));
}

#[test]
fn only_a_spell_deals_prevented_damage_to_the_sources_controller() {
    const SHIELD: Effect = prevent_next_to_you_and_damage_controller();
    const RED_ONLY: Effect = Effect::Damage(DamageInstruction::PreventDamage {
        to: Recipients::Players(you()),
        prevention: Prevention::NextTimeDealtBack,
        from: Some(&Filter::Colors(Colors::RED)),
        side: PreventSide::To,
        combat_only: false,
        then: None,
    });
    const SPELL: &[Ability] = &[Ability::spell().effect(&SHIELD)];
    const RED_SOURCE: &[Ability] = &[Ability::spell().effect(&RED_ONLY)];
    const NOT_A_SPELL: &[Ability] = &[Ability::triggered(&Trigger::ENTERS).effect(&SHIELD)];
    assert_eq!(checked(SPELL), Ok(()));
    assert!(checked(RED_SOURCE).is_err());
    assert!(checked(NOT_A_SPELL).is_err());
}

#[test]
fn a_spell_deals_what_its_shield_prevents_to_its_second_target() {
    const TWO: &[TargetSpec] = &[TargetSpec::creature(), TargetSpec::any_target()];
    const SHIELD: Effect = prevent_next_amount_then(&Amount::Fixed(2), 1);
    const DEALS: Ability =
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&deals_prevented_damage());
    const SPELL: &[Ability] = &[Ability::spell().targeting(TWO).effect(&SHIELD), DEALS];
    const ONE_TARGET: &[Ability] = &[
        Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&SHIELD),
        DEALS,
    ];
    const NO_RIDER: &[Ability] = &[Ability::spell().targeting(TWO).effect(&SHIELD)];
    const NOT_A_SPELL: &[Ability] = &[
        Ability::triggered(&Trigger::ENTERS)
            .targeting(TWO)
            .effect(&SHIELD),
        DEALS,
    ];
    assert_eq!(checked(SPELL), Ok(()));
    assert!(checked(ONE_TARGET).is_err());
    assert_eq!(checked(NO_RIDER), Err(Malformed::PreventionRider));
    assert!(checked(NOT_A_SPELL).is_err());
}

#[test]
fn a_prevention_that_removes_counters_names_a_reflexive_ability() {
    const REMOVES: Ability = Ability::replacing(&Replacement::prevents_damage_removing_counters(
        CounterKind::PlusOne,
        1,
    ));
    const REFLEXIVE: &[Ability] = &[
        REMOVES,
        Ability::triggered(&Trigger::REFLEXIVE).effect(&draw(you(), 1)),
    ];
    assert_eq!(checked(REFLEXIVE), Ok(()));
    assert_eq!(checked(&[REMOVES]), Err(Malformed::PreventionRider));
}

#[test]
fn for_each_color_is_a_choice_and_its_counters() {
    const AMONG: Objects = Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Chosen(ChosenKind::Color),
    };
    const fn pick(purpose: Purpose) -> Effect {
        choose(you(), AMONG, Prompt::new(purpose).most(1))
    }
    const PUT: Effect = add_counters(those(), CounterKind::PlusOne, 1);
    const WELL_FORMED: &[Ability] = &[Ability::spell().effect(&for_each_color(&sequence(&[
        pick(Purpose::ChooseOfColor),
        PUT,
    ])))];
    const PLAIN: &[Ability] =
        &[Ability::spell().effect(&for_each_color(&sequence(&[pick(Purpose::Choose), PUT])))];
    const NO_CHOICE: &[Ability] = &[Ability::spell().effect(&for_each_color(&draw(you(), 1)))];
    assert_eq!(checked(WELL_FORMED), Ok(()));
    assert_eq!(checked(PLAIN), Err(Malformed::ForEachColor));
    assert_eq!(checked(NO_CHOICE), Err(Malformed::ForEachColor));
}

/// An amount for each permanent is the whole count of an `AddCounters`, and `Objects::Each` is that
/// permanent only within it. A base power is read of that permanent, of the ability's source and of what
/// the ability triggered on, whose snapshots keep it. No stat but power is compared with it, and no
/// filter of a source of damage or a creature that dies reads it.
#[test]
fn a_base_power_is_read_only_where_something_keeps_it() {
    use crate::effect::Comparison;
    use crate::effect::build::{creature, permanents, this};
    use crate::filter::stat::power_above_base;
    use crate::filter::{Stat, StatValue};
    use crate::trigger::{Dealing, DealtTo, Subject};
    const EACH: Amount = Amount::BasePower(Objects::Each);
    const fn put(count: Amount) -> Effect {
        Effect::AddCounters {
            objects: permanents(creature()),
            kind: CounterKind::PlusOne,
            count,
        }
    }
    const OWN: &[Ability] = &[Ability::spell().effect(&put(Amount::OfEach(&EACH)))];
    const NESTED: &[Ability] =
        &[Ability::spell().effect(&put(Amount::Plus(1, &Amount::OfEach(&EACH))))];
    const UNBOUND: &[Ability] = &[Ability::spell().effect(&put(EACH))];
    const OF_TARGET: &[Ability] = &[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put(Amount::OfEach(&Amount::BasePower(target()))))];
    const OF_THIS: &[Ability] = &[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: you(),
            count: Amount::BasePower(this()),
        }),
    ];
    const OF_THE_DEAD: &[Ability] = &[Ability::triggered(&Trigger::DIES).effect(&Effect::Draw {
        player: you(),
        count: Amount::BasePower(Objects::TriggeredOn),
    })];
    static BURIED: Trigger = Trigger::of(
        crate::TriggerEvent::PutIntoGraveyard {
            from: Some(crate::Zone::Battlefield),
        },
        Subject::A(creature()),
    );
    const OF_THE_BURIED: &[Ability] = &[Ability::triggered(&BURIED).effect(&Effect::Draw {
        player: you(),
        count: Amount::BasePower(Objects::TriggeredOn),
    })];
    const TOUGH: Filter = Filter::stat(Stat::Toughness, Comparison::MoreThan, StatValue::BasePower);
    const TOUGHNESS: &[Ability] = &[Ability::spell().effect(&Effect::Tap(permanents(TOUGH)))];
    static DEALS: Trigger = Trigger::deals_damage(
        Subject::A(power_above_base()),
        Dealing::Any,
        DealtTo::Player,
    );
    static DIES: Trigger = Trigger::of(crate::TriggerEvent::Dies, Subject::A(power_above_base()));
    const SOURCE: &[Ability] = &[Ability::triggered(&DEALS).effect(&draw(you(), 1))];
    const DEAD: &[Ability] = &[Ability::triggered(&DIES).effect(&draw(you(), 1))];
    assert_eq!(checked(OWN), Ok(()));
    assert!(matches!(checked(NESTED), Err(Malformed::NotYet(_))));
    assert_eq!(checked(UNBOUND), Err(Malformed::Each));
    assert!(matches!(checked(OF_TARGET), Err(Malformed::NotYet(_))));
    assert_eq!(checked(OF_THIS), Ok(()));
    assert_eq!(checked(OF_THE_DEAD), Ok(()));
    assert_eq!(checked(OF_THE_BURIED), Ok(()));
    assert_eq!(
        checked(TOUGHNESS),
        Err(Malformed::StatValue(StatValue::BasePower))
    );
    assert!(matches!(checked(SOURCE), Err(Malformed::NotYet(_))));
    assert!(matches!(checked(DEAD), Err(Malformed::NotYet(_))));
}

#[test]
fn base_power_and_toughness_filters_work_in_enters_triggers_and_battlefield_costs() {
    use crate::effect::Comparison;
    use crate::effect::build::permanents;
    use crate::filter::{Stat, StatValue};
    use crate::trigger::Subject;
    const BASE_TOUGH_AT_MOST: Filter = Filter::stat(
        Stat::BaseToughness,
        Comparison::AtMost,
        StatValue::Number(1),
    );
    const BASE_POWER_AT_MOST: Filter =
        Filter::stat(Stat::BasePower, Comparison::AtMost, StatValue::Number(2));
    static ENTERS: Trigger =
        Trigger::of(crate::TriggerEvent::Enters, Subject::A(BASE_TOUGH_AT_MOST));
    static DIES_TOUGH: Trigger =
        Trigger::of(crate::TriggerEvent::Dies, Subject::A(BASE_TOUGH_AT_MOST));
    const ENTERS_AB: &[Ability] = &[Ability::triggered(&ENTERS).effect(&draw(you(), 1))];
    const DIES_TOUGH_AB: &[Ability] = &[Ability::triggered(&DIES_TOUGH).effect(&draw(you(), 1))];
    const SAC_COST: &[Ability] = &[Ability::activated(crate::Cost::of_parts(&[
        crate::CostPart::sacrifice(BASE_POWER_AT_MOST),
    ]))
    .effect(&draw(you(), 1))];
    const SAC_EFFECT: &[Ability] = &[Ability::spell().effect(&Effect::SacrificeChosen {
        player: crate::Players::You,
        filter: BASE_TOUGH_AT_MOST,
        count: Amount::Fixed(1),
        other: false,
        distinct_types: crate::Types::NONE,
    })];
    const TOUGH_VS_BASE: Filter =
        Filter::stat(Stat::BaseToughness, Comparison::Equal, StatValue::BasePower);
    const BAD_TOUGH: &[Ability] =
        &[Ability::spell().effect(&Effect::Tap(permanents(TOUGH_VS_BASE)))];
    assert_eq!(checked(ENTERS_AB), Ok(()));
    assert!(matches!(checked(DIES_TOUGH_AB), Err(Malformed::NotYet(_))));
    assert_eq!(checked(SAC_COST), Ok(()));
    assert_eq!(checked(SAC_EFFECT), Ok(()));
    assert_eq!(
        checked(BAD_TOUGH),
        Err(Malformed::StatValue(StatValue::BasePower))
    );
}

#[test]
fn a_shield_from_all_sources_names_them_and_covers_you_and_your_permanents() {
    const YOURS: Objects = Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Any,
    };
    const COVERS: &[Ability] =
        &[Ability::spell().effect(&prevent_all_damage_by(YOURS, &Filter::Any))];
    const ANY_SOURCE: &[Ability] = &[Ability::spell().effect(&prevent_damage(
        Recipients::Players(Players::You),
        Prevention::AllFromSources,
        None,
        PreventSide::To,
        false,
    ))];
    const EACH_PLAYER: &[Ability] = &[Ability::spell().effect(&prevent_damage(
        Recipients::Players(Players::EachPlayer),
        Prevention::AllFromSources,
        Some(&Filter::Any),
        PreventSide::To,
        false,
    ))];
    const FROM_SPELLS_TOO: &[Ability] = &[Ability::spell().effect(&prevent_all_damage_from(
        &Filter::Any,
        Recipients::Permanents(YOURS),
    ))];
    const EVERYTHING: Recipients = Recipients::Both(
        Players::EachPlayer,
        Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: &Players::EachPlayer,
            filter: Filter::Any,
        },
    );
    const NONHUMAN: Filter = Filter::Not(&Filter::Subtype(crate::Subtype::Human));
    const THEIRS: Filter = Filter::Whose(&Players::EachOpponent);
    const TO_EVERYTHING: &[Ability] =
        &[Ability::spell().effect(&prevent_all_damage_from(&NONHUMAN, EVERYTHING))];
    // Each player's shield would read "an opponent" as an opponent of that player.
    const TO_EVERYTHING_FROM_THEIRS: &[Ability] =
        &[Ability::spell().effect(&prevent_all_damage_from(&THEIRS, EVERYTHING))];
    assert_eq!(checked(COVERS), Ok(()));
    assert_eq!(checked(FROM_SPELLS_TOO), Ok(()));
    assert_eq!(checked(TO_EVERYTHING), Ok(()));
    assert!(matches!(
        checked(TO_EVERYTHING_FROM_THEIRS),
        Err(Malformed::NotYet(_))
    ));
    assert!(matches!(checked(ANY_SOURCE), Err(Malformed::NotYet(_))));
    assert!(matches!(checked(EACH_PLAYER), Err(Malformed::NotYet(_))));
}

/// "Sources of the color of your choice" is kept by a shield on a target, a creature or a player.
/// A shield on a group of permanents reads its filter later and has no room for the color.
#[test]
fn a_shield_against_a_chosen_color_is_on_a_target() {
    const CHOSEN: Filter = Filter::Chosen(ChosenKind::Color);
    const TO_CREATURE: &[Ability] =
        &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&prevent_all_damage_from(
                &CHOSEN,
                Recipients::Permanents(Objects::Target(SpecIx::new(0))),
            ))];
    const TO_ANY: &[Ability] =
        &[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&prevent_all_damage_from(
                &CHOSEN,
                Recipients::target(SpecIx::new(0)),
            ))];
    const TO_YOURS: &[Ability] = &[Ability::spell().effect(&prevent_all_damage_from(
        &CHOSEN,
        Recipients::Permanents(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Any,
        }),
    ))];
    assert_eq!(checked(TO_CREATURE), Ok(()));
    assert_eq!(checked(TO_ANY), Ok(()));
    assert!(checked(TO_YOURS).is_err());
}

#[test]
fn a_counter_limited_to_a_type_is_one_the_permanent_enters_with() {
    use CounterKind::{Flying, Loyalty, PlusOne};
    static BOTH: PutOnto = returned(&[(PlusOne, Amount::Fixed(1)), (Loyalty, Amount::Fixed(1))]);
    const CARD: &[TargetSpec] = &[TargetSpec::graveyard_card(Filter::Any)];
    const fn spell(only: &'static [(CounterKind, crate::Types)]) -> Effect {
        Effect::Bring(crate::Bring::ReturnCountedByType { put: &BOTH, only })
    }
    const CREATURE: crate::Types = crate::Types::CREATURE;
    static EACH: Effect = spell(&[(PlusOne, CREATURE), (Loyalty, crate::Types::PLANESWALKER)]);
    static ONE: Effect = spell(&[(PlusOne, CREATURE)]);
    static NONE: Effect = spell(&[]);
    static NOT_GIVEN: Effect = spell(&[(Flying, CREATURE)]);
    static TWICE: Effect = spell(&[(PlusOne, CREATURE), (PlusOne, CREATURE)]);
    static NO_TYPE: Effect = spell(&[(PlusOne, crate::Types::NONE)]);
    let check = |effect: &'static Effect| {
        checked(Box::leak(Box::new([Ability::spell()
            .targeting(CARD)
            .effect(effect)])))
    };
    assert_eq!(check(&EACH), Ok(()));
    assert_eq!(check(&ONE), Ok(()));
    for refused in [&NONE, &NOT_GIVEN, &TWICE, &NO_TYPE] {
        assert_eq!(check(refused), Err(Malformed::ArrivalCounters));
    }
}

/// A filter that limits a counter is one that the permanent is asked as it enters: types, a subtype
/// or {X} in its mana cost.
#[test]
fn a_counter_limited_by_a_filter_asks_for_types_or_a_subtype() {
    use CounterKind::{Charge, PlusOne};
    static BOTH: PutOnto = returned(&[(PlusOne, Amount::Fixed(1)), (Charge, Amount::Fixed(1))]);
    const CARD: &[TargetSpec] = &[TargetSpec::graveyard_card(Filter::Any)];
    const fn spell(only: &'static [(CounterKind, &'static Filter)]) -> Effect {
        Effect::Bring(crate::Bring::ReturnCountedByFilter { put: &BOTH, only })
    }
    const CREATURE: &Filter = &Filter::Types(crate::Types::CREATURE);
    const SPACECRAFT: &Filter = &Filter::Subtype(crate::Subtype::Spacecraft);
    static EACH: Effect = spell(&[(PlusOne, CREATURE), (Charge, SPACECRAFT)]);
    static NONE: Effect = spell(&[]);
    static TWICE: Effect = spell(&[(PlusOne, CREATURE), (PlusOne, SPACECRAFT)]);
    static HAS_X: Effect = spell(&[(PlusOne, &Filter::ManaCostHasX)]);
    static TAPPED: Effect = spell(&[(PlusOne, &Filter::Tapped)]);
    let check = |effect: &'static Effect| {
        checked(Box::leak(Box::new([Ability::spell()
            .targeting(CARD)
            .effect(effect)])))
    };
    assert_eq!(check(&EACH), Ok(()));
    assert_eq!(check(&HAS_X), Ok(()));
    for refused in [&NONE, &TWICE, &TAPPED] {
        assert_eq!(check(refused), Err(Malformed::ArrivalCounters));
    }
}

/// What follows a shield about one target reads that target alone, so the shield names one, and
/// life follows the damage it would deal while counters follow the damage it would be dealt.
#[test]
fn what_follows_a_shield_about_a_target_matches_its_side() {
    const GAIN: Ability =
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&gain_prevented_life());
    const GROW: Ability = Ability::replacing(&Replacement::IF_PREVENTED)
        .effect(&counters_for_prevented(CounterKind::PlusOne));
    const NEXT: Effect = prevent_damage_by_target_then(Prevention::NextTime, 1);
    const ALL: Effect = prevent_damage_by_target_then(Prevention::All, 1);
    const TO_IT: Effect = prevent_next_to_target_then(3, 1);
    const TWO: &[TargetSpec] = &[TargetSpec::creature(), TargetSpec::creature()];
    static BY_CREATURE: [Ability; 2] = [
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&NEXT),
        GAIN,
    ];
    static BY_SPELL: [Ability; 2] = [
        Ability::spell().target(&TargetSpec::spell()).effect(&ALL),
        GAIN,
    ];
    static TO_CREATURE: [Ability; 2] = [
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&TO_IT),
        GROW,
    ];
    static GROWS_AS_IT_DEALS: [Ability; 2] = [
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&NEXT),
        GROW,
    ];
    static OF_TWO: [Ability; 2] = [Ability::spell().targeting(TWO).effect(&NEXT), GAIN];
    assert_eq!(checked(&BY_CREATURE), Ok(()));
    assert_eq!(checked(&BY_SPELL), Ok(()));
    assert_eq!(checked(&TO_CREATURE), Ok(()));
    assert_eq!(checked(&GROWS_AS_IT_DEALS), Err(Malformed::PreventionRider));
    assert_eq!(checked(&OF_TWO), Err(Malformed::PreventionRider));
}
