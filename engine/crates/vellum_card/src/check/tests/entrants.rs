//! What a "whenever one or more ... enter" ability may say of the permanents that entered
//! ([`Objects::Carried`], [`PaidAmount::ManaSpentOnEntrants`]), which no other enters ability keeps,
//! and "whenever one or more ... are put into exile" of the cards that were.

use super::checked;
use crate::ability::Ability;
use crate::effect::build::{create_copy, destroy, draw, sacrifice, you};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, PaidAmount, Players};
use crate::filter::Filter;
use crate::ids::ZoneSet;
use crate::trigger::{Subject, Trigger, TriggerEvent};

const TOGETHER: Trigger = Trigger::of(TriggerEvent::Enters, Subject::A(Filter::Any)).batched();
const NO_MANA: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::ManaSpentOnEntrants),
    Comparison::Equal,
    Amount::Fixed(0),
);

static COPIES: [Ability; 1] =
    [Ability::triggered(&TOGETHER).effect(&create_copy(you(), Objects::Carried))];
static COPIES_ONE: [Ability; 1] =
    [Ability::triggered(&Trigger::ENTERS).effect(&create_copy(you(), Objects::Carried))];
static YOURS: [Ability; 1] =
    [Ability::triggered(&TOGETHER).effect(&sacrifice(Objects::CarriedYouControl))];

#[test]
fn only_permanents_that_enter_together_are_carried() {
    assert_eq!(checked(&COPIES), Ok(()));
    assert!(checked(&COPIES_ONE).is_err());
    assert!(checked(&YOURS).is_err());
}

static FREE: [Ability; 1] = [Ability::triggered(&TOGETHER)
    .only_if(&NO_MANA)
    .effect(&draw(you(), 1))];
static FREE_ONE: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS)
    .only_if(&NO_MANA)
    .effect(&draw(you(), 1))];

#[test]
fn only_permanents_that_enter_together_say_what_was_spent_on_all_of_them() {
    assert_eq!(checked(&FREE), Ok(()));
    assert!(checked(&FREE_ONE).is_err());
}

static THIS_AND_OTHERS: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::ThisOr(Filter::Any)).batched();
static THIS_AND_OTHERS_DIE: Trigger =
    Trigger::of(TriggerEvent::Dies, Subject::ThisOr(Filter::Any)).batched();
static ENTER: [Ability; 1] = [Ability::triggered(&THIS_AND_OTHERS).effect(&draw(you(), 1))];
static DIE: [Ability; 1] = [Ability::triggered(&THIS_AND_OTHERS_DIE).effect(&draw(you(), 1))];

#[test]
fn this_and_or_others_is_said_only_of_entering() {
    assert_eq!(checked(&ENTER), Ok(()));
    assert!(checked(&DIE).is_err());
}

const THAT_MUCH: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::Carried,
};

#[test]
fn a_batch_can_carry_its_size_for_counters_on_the_source() {
    const COUNTERS: Effect = Effect::AddCounters {
        objects: Objects::This,
        kind: crate::CounterKind::PlusOne,
        count: Amount::Carried,
    };
    const OTHERS: Trigger =
        Trigger::of(TriggerEvent::Enters, Subject::Another(Filter::Any)).batched();
    static SIZE: [Ability; 1] = [Ability::triggered(&TOGETHER).effect(&COUNTERS)];
    static SINGLE: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS).effect(&COUNTERS)];
    static OTHER: [Ability; 1] = [Ability::triggered(&OTHERS).effect(&COUNTERS)];
    static BOTH: [Ability; 1] = [Ability::triggered(&TOGETHER)
        .only_if(&NO_MANA)
        .effect(&COUNTERS)];

    assert_eq!(checked(&SIZE), Ok(()));
    for refused in [&SINGLE, &OTHER, &BOTH] {
        assert!(checked(refused).is_err());
    }
}

/// "Whenever you untap one or more ... during your untap step" and "whenever one or more ... die"
/// that adds up their power are about several permanents, keep a number of them and name none.
#[test]
fn events_that_keep_a_number_are_batched_and_name_no_object() {
    const UNTAPS: Trigger = Trigger::you_untap_in_untap_step(Filter::Any);
    const DIES: Trigger = Trigger::dies_totaling_power(Filter::Any);
    static NUMBERS: [Ability; 2] = [
        Ability::triggered(&UNTAPS).effect(&THAT_MUCH),
        Ability::triggered(&DIES).effect(&THAT_MUCH),
    ];
    static DESTROYS: [Ability; 1] =
        [Ability::triggered(&UNTAPS).effect(&destroy(Objects::TriggeredOn))];
    static ONE_AT_A_TIME: [Ability; 1] = [Ability::triggered(&Trigger::of(
        TriggerEvent::DiesTotalingPower,
        Subject::A(Filter::Any),
    ))
    .effect(&draw(you(), 1))];
    static ANYONE_UNTAPS: [Ability; 1] =
        [Ability::triggered(&UNTAPS.whose(Players::EachPlayer)).effect(&draw(you(), 1))];

    assert_eq!(checked(&NUMBERS), Ok(()));
    for refused in [&DESTROYS, &ONE_AT_A_TIME, &ANYONE_UNTAPS] {
        assert!(checked(refused).is_err());
    }
}

static COPIES_EXILED: [Ability; 1] =
    [
        Ability::triggered(&Trigger::put_into_exile(ZoneSet::GRAVEYARD, Filter::Any))
            .effect(&create_copy(you(), Objects::Carried)),
    ];
static COPIES_EITHER: [Ability; 1] =
    [
        Ability::triggered(&Trigger::permanent_or_card_put_into_exile(
            ZoneSet::BATTLEFIELD,
            Filter::Any,
        ))
        .effect(&create_copy(you(), Objects::Carried)),
    ];
static FROM_HAND: [Ability; 1] = [
    Ability::triggered(&Trigger::permanent_or_card_put_into_exile(
        ZoneSet::HAND,
        Filter::Any,
    ))
    .effect(&draw(you(), 1)),
];

static FROM_ANYWHERE: [Ability; 1] =
    [
        Ability::triggered(&Trigger::put_into_exile_from_anywhere(Filter::Any))
            .effect(&draw(you(), 1)),
    ];

#[test]
fn cards_put_into_exile_together_are_carried() {
    assert_eq!(checked(&FROM_ANYWHERE), Ok(()));
    assert_eq!(checked(&COPIES_EXILED), Ok(()));
    assert_eq!(checked(&COPIES_EITHER), Ok(()));
    assert!(checked(&FROM_HAND).is_err());
}

/// "Whenever a creature is exiled from the battlefield" is about each permanent, and names no
/// batch. A card that leaves another zone is matched only as one of "one or more".
#[test]
fn a_permanent_exiled_alone_is_from_the_battlefield() {
    const EACH: Trigger = Trigger::exiled_from_battlefield(Subject::A(Filter::Any));
    static EACH_DRAWS: [Ability; 1] = [Ability::triggered(&EACH).effect(&draw(you(), 1))];
    static OTHER_DRAWS: [Ability; 1] =
        [
            Ability::triggered(&Trigger::exiled_from_battlefield(Subject::Another(
                Filter::Any,
            )))
            .effect(&draw(you(), 1)),
        ];
    static EACH_CARRIES: [Ability; 1] =
        [Ability::triggered(&EACH).effect(&create_copy(you(), Objects::Carried))];
    static FROM_GRAVEYARD: [Ability; 1] = [Ability::triggered(&Trigger::of(
        TriggerEvent::PermanentOrCardPutIntoExile {
            from: ZoneSet::GRAVEYARD,
        },
        Subject::A(Filter::Any),
    ))
    .effect(&draw(you(), 1))];

    assert_eq!(checked(&EACH_DRAWS), Ok(()));
    assert_eq!(checked(&OTHER_DRAWS), Ok(()));
    assert!(checked(&EACH_CARRIES).is_err());
    assert!(checked(&FROM_GRAVEYARD).is_err());
}

#[test]
fn copies_outside_entry_cannot_use_an_as_it_enters_exception() {
    use crate::{
        CardDef, CopyChange, CopyException, CounterKind, ExceptIx, Face, Keywords, Malformed,
    };
    const COPY: Effect =
        crate::effect::build::create_copy_except(you(), Objects::This, ExceptIx::new(0));
    static FACE: Face = Face::EMPTY
        .abilities(&[Ability::spell().effect(&COPY)])
        .excepts(&[
            CopyException(&[CopyChange::IfCreature {
                except: ExceptIx::new(1),
                counter: CounterKind::PlusOne,
                count: 2,
            }]),
            CopyException(&[CopyChange::AddKeywords(Keywords::CHANGELING)]),
        ]);
    static TRANSFORM: Face = FACE.abilities(&[Ability::replacing(
        &crate::Replacement::this_transforms(crate::Rewrite::BecomeCopyOf {
            of: Objects::This,
            except: ExceptIx::new(0),
        }),
    )]);
    for face in [&FACE, &TRANSFORM] {
        let def = CardDef {
            name: "Test",
            shape: crate::definition::Shape::Single,
            faces: std::slice::from_ref(face),
            tokens: &[],
        };
        assert_eq!(def.check(), Err(Malformed::Copy));
    }
}

/// The one ability is delayed or it is not, so an event that says otherwise is refused: it would
/// make the object trigger as though the ability were its own.
#[test]
fn both_events_of_a_delayed_ability_are_delayed() {
    static NEITHER: [Ability; 1] =
        [Ability::triggered(&Trigger::ENTERS.also(&Trigger::LEAVES)).effect(&draw(you(), 1))];
    static ONE: [Ability; 1] = [
        Ability::triggered(&Trigger::DIES.next().also(&Trigger::LEAVES)).effect(&draw(you(), 1)),
    ];
    assert_eq!(checked(&NEITHER), Ok(()));
    assert!(checked(&ONE).is_err());
}
