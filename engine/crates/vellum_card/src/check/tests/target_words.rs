//! "X target artifacts" ([`TargetSpec::exactly_x`]) is for a spell's own targets, and "with
//! different names" ([`TargetSpec::different`]) for a choice of several objects that may be
//! none. "This card's other abilities" ([`Modification::GrantOthers`]) needs a face that
//! lists them. A cost that settles X ([`Ability::x_from_cost`]) says which object does.

use super::checked;
use crate::ChosenKind;
use crate::ability::{Ability, Modal, Mode};
use crate::check::Malformed;
use crate::continuous::{Duration, Modification};
use crate::cost::{CastingKind, CastingOption, Cost, CostPart};
use crate::definition::{CardDef, Face, Shape};
use crate::effect::build::{modify, target};
use crate::effect::{Effect, Quality};
use crate::ids::Zone;
use crate::filter::{Filter, stat::mana_value_is_x};
use crate::mana::ManaCost;
use crate::target::{TargetKind, TargetSpec};
use crate::trigger::Trigger;

static TAP: Effect = Effect::Tap(target());

const X: TargetSpec = TargetSpec::exactly_x(TargetKind::Permanent, Filter::Any);
const SIX: TargetSpec = TargetSpec::up_to(6, TargetKind::GraveyardCard, Filter::Any);

static X_SPELL: [Ability; 1] = [Ability::spell().targeting(&[X]).effect(&TAP)];
static X_ACTIVATED: [Ability; 1] = [Ability::activated(Cost::NONE).targeting(&[X]).effect(&TAP)];
static X_PAID: [Ability; 1] = [Ability::activated(Cost::mana(ManaCost {
    x: 1,
    ..ManaCost::generic(0)
}))
.targeting(&[X])
.effect(&TAP)];
static X_SACRIFICED: [Ability; 1] = [Ability::activated(Cost::of_parts(&[
    CostPart::sacrifice_x_others(Filter::Any),
]))
.targeting(&[X])
.effect(&TAP)];
static X_COUNTERS: [Ability; 1] = [Ability::activated(Cost::of_parts(&[CostPart::remove_x(
    crate::CounterKind::Ki,
)]))
.targeting(&[X])
.effect(&TAP)];
static ANY_COUNTERS: [Ability; 1] = [Ability::activated(Cost::of_parts(&[
    CostPart::remove_any_number(crate::CounterKind::Ki),
]))
.targeting(&[X])
.effect(&TAP)];
static X_ENTERS: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS)
    .targeting(&[X])
    .effect(&TAP)];
static X_DIES: [Ability; 1] = [Ability::triggered(&Trigger::DIES)
    .targeting(&[X])
    .effect(&TAP)];
static X_MODES: [Mode; 2] = [
    Mode::new(&TAP, &[X]),
    Mode::new(&TAP, &[TargetSpec::creature()]),
];
static X_MODE: [Ability; 1] = [Ability::modal(&Modal::choose_one(&X_MODES))];
static X_COSTED: [Mode; 1] = [Mode::new(&TAP, &[X]).costed(ManaCost::generic(1), None)];
static X_MODE_COSTED: [Ability; 1] = [Ability::modal(&const { Modal::spree(&X_COSTED) })];
static X_MODE_ENTERS: [Ability; 1] =
    [Ability::triggered(&Trigger::ENTERS).choosing(&const { Modal::choose_one(&X_MODES) })];
const OF_CHOSEN_TYPE: TargetSpec = TargetSpec::exactly_x(
    TargetKind::Permanent,
    Filter::Chosen(ChosenKind::CreatureType),
);
static CHOSEN_TYPE: [Ability; 1] = [Ability::spell().targeting(&[OF_CHOSEN_TYPE]).effect(&TAP)];
static CHOSEN_TWICE: [Ability; 1] = [Ability::spell()
    .targeting(&[OF_CHOSEN_TYPE, OF_CHOSEN_TYPE])
    .effect(&TAP)];
static CHOSEN_COLOR: [Ability; 1] = [Ability::spell()
    .targeting(&[TargetSpec::one(
        TargetKind::Permanent,
        Filter::Chosen(ChosenKind::Color),
    )])
    .effect(&TAP)];
static CHOSEN_MODES: [Mode; 2] = [
    Mode::new(&TAP, &[OF_CHOSEN_TYPE]),
    Mode::new(&TAP, &[TargetSpec::creature()]),
];
static CHOSEN_MODE: [Ability; 1] = [Ability::modal(&Modal::choose_one(&CHOSEN_MODES))];
static NAMES: [Ability; 1] = [Ability::spell()
    .targeting(&[SIX.different(Quality::Name)])
    .effect(&TAP)];
static COLORS: [Ability; 1] = [Ability::spell()
    .targeting(&[SIX.different(Quality::Color)])
    .effect(&TAP)];
static ONE_NAME: [Ability; 1] = [Ability::spell()
    .targeting(&[TargetSpec::creature().different(Quality::Name)])
    .effect(&TAP)];
static X_MANA_VALUES: [Ability; 1] = [Ability::spell()
    .targeting(&[X.different(Quality::ManaValue)])
    .effect(&TAP)];
static X_NAMES: [Ability; 1] = [Ability::spell()
    .targeting(&[X.different(Quality::Name)])
    .effect(&TAP)];
static OTHERS: [Ability; 2] = [
    Ability::activated(Cost::NONE)
        .effect(&TAP)
        .targeting(&[TargetSpec::creature()]),
    Ability::activated(Cost::NONE)
        .targeting(&[TargetSpec::creature()])
        .effect(&modify(
            target(),
            &[Modification::GrantOthers],
            Duration::Indefinite,
        )),
];

static PAID_TRIGGER: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS)
    .targeting(&[TargetSpec::creature().if_paid(CastingKind::Kicker)])
    .effect(&TAP)];
static PAID_SPELL: [Ability; 1] = [Ability::spell()
    .targeting(&[TargetSpec::creature().if_paid(CastingKind::Kicker)])
    .effect(&TAP)];

#[test]
fn a_target_for_a_paid_cost_belongs_to_a_spell_with_that_cost() {
    const KICKER: CastingOption = CastingOption::Kicker {
        cost: ManaCost::generic(1),
        min_x: 0,
        parts: &[],
    };
    let kicked = |abilities| {
        let face: &'static Face = Box::leak(Box::new(
            Face::EMPTY.casting(&[KICKER]).abilities(abilities),
        ));
        CardDef {
            name: "Test",
            shape: Shape::Single,
            faces: std::slice::from_ref(face),
            tokens: &[],
        }
        .check()
    };
    assert_eq!(kicked(&PAID_SPELL), Ok(()));
    assert_eq!(kicked(&PAID_TRIGGER), Err(Malformed::PaidTarget));
    assert_eq!(checked(&PAID_SPELL), Err(Malformed::Paid));
}

#[test]
fn x_targets_belong_to_what_announces_x() {
    assert_eq!(checked(&X_SPELL), Ok(()));
    assert_eq!(checked(&X_PAID), Ok(()));
    assert_eq!(checked(&X_SACRIFICED), Ok(()));
    assert_eq!(checked(&X_COUNTERS), Ok(()));
    assert_eq!(checked(&ANY_COUNTERS), Err(Malformed::ExactlyX));
    assert_eq!(checked(&X_ACTIVATED), Err(Malformed::ExactlyX));
    assert_eq!(checked(&X_ENTERS), Ok(()));
    assert_eq!(checked(&X_DIES), Err(Malformed::ExactlyX));
    assert_eq!(checked(&X_MODE), Ok(()));
    assert_eq!(checked(&X_MODE_COSTED), Err(Malformed::ExactlyX));
    assert_eq!(checked(&X_MODE_ENTERS), Err(Malformed::ExactlyX));
}

#[test]
fn several_objects_can_differ_in_a_quality_with_one_value() {
    assert_eq!(checked(&NAMES), Ok(()));
    assert_eq!(checked(&COLORS), Err(Malformed::Different));
    assert_eq!(checked(&ONE_NAME), Err(Malformed::Different));
    // "X target cards with different mana values". An object may have two names, so which X targets
    // have different names can depend on the order in which they are chosen.
    assert_eq!(checked(&X_MANA_VALUES), Ok(()));
    assert_eq!(checked(&X_NAMES), Err(Malformed::Different));
}

#[test]
fn a_face_lists_the_other_abilities_it_grants() {
    assert_eq!(checked(&OTHERS), Err(Malformed::GrantOthers));
}

/// "Sacrifice a creature with mana value X" needs the ability that says its cost settles X, and
/// that ability a cost that does.
#[test]
fn a_cost_that_settles_x_and_its_ability_go_together() {
    const SETTLES: Cost = Cost::of_parts(&[CostPart::sacrifice(mana_value_is_x())]);
    const PLAIN: Cost = Cost::of_parts(&[CostPart::sacrifice(Filter::Any)]);
    const PRICED: Cost = Cost::of(
        ManaCost::generic(1),
        &[CostPart::sacrifice(mana_value_is_x())],
    );
    const X_DISCARDS: Cost = Cost::of(ManaCost::X, &[CostPart::discard(mana_value_is_x())]);
    const X_SACRIFICES: Cost = Cost::of(ManaCost::X, &[CostPart::sacrifice(mana_value_is_x())]);
    const X_EXILES: Cost = Cost::of(
        ManaCost::X,
        &[CostPart::exile(1, Zone::Graveyard, mana_value_is_x())],
    );
    static EXILED_X: [Ability; 1] = [Ability::activated(X_EXILES).x_from_cost()];
    static EXILED_X_UNSAID: [Ability; 1] = [Ability::activated(X_EXILES)];
    static SAME_X: [Ability; 1] = [Ability::activated(X_DISCARDS).x_from_cost()];
    static SAME_X_UNSAID: [Ability; 1] = [Ability::activated(X_DISCARDS)];
    static SACRIFICED_X: [Ability; 1] = [Ability::activated(X_SACRIFICES).x_from_cost()];
    static BOTH: [Ability; 1] = [Ability::activated(SETTLES).x_from_cost()];
    static UNSAID: [Ability; 1] = [Ability::activated(SETTLES)];
    static UNSETTLED: [Ability; 1] = [Ability::activated(PLAIN).x_from_cost()];
    static WITH_MANA: [Ability; 1] = [Ability::activated(PRICED).x_from_cost()];
    assert_eq!(checked(&BOTH), Ok(()));
    assert_eq!(checked(&UNSAID), Err(Malformed::XFromCost));
    assert_eq!(checked(&UNSETTLED), Err(Malformed::XFromCost));
    assert_eq!(checked(&WITH_MANA), Err(Malformed::XFromCost));
    // The card discarded says what the {X} of the mana cost is, and a sacrifice does not yet.
    assert_eq!(checked(&SAME_X), Ok(()));
    assert_eq!(checked(&SAME_X_UNSAID), Err(Malformed::XFromCost));
    assert_eq!(checked(&SACRIFICED_X), Err(Malformed::XFromCost));
    // So does the card exiled from a graveyard, and without saying so no X would be tied to it.
    assert_eq!(checked(&EXILED_X), Ok(()));
    assert_eq!(checked(&EXILED_X_UNSAID), Err(Malformed::XFromCost));
}

/// The number of players says how many targets "for each player, choose target permanent that
/// player controls" takes, so no other target may be told apart from them.
#[test]
fn one_target_for_each_player_is_never_linked_to_another() {
    const EACH: TargetSpec = TargetSpec::permanent(Filter::Any).one_for_each_player();
    static ALONE: [Ability; 1] = [Ability::triggered(&Trigger::ATTACKS)
        .targeting(&[EACH])
        .effect(&TAP)];
    static LINKED: [Ability; 1] = [Ability::triggered(&Trigger::ATTACKS)
        .targeting(&[EACH, TargetSpec::creature().distinct()])
        .effect(&TAP)];
    assert!(EACH.one_each() && EACH.several());
    assert!(
        !TargetSpec::permanent(Filter::Any)
            .for_each_player()
            .one_each()
    );
    assert_eq!(checked(&ALONE), Ok(()));
    assert!(matches!(checked(&LINKED), Err(Malformed::NotYet(_))));
}

/// "Of the creature type of your choice": a spell's caster chooses one creature type, for one
/// instance of the word "target", and a modal spell has none.
#[test]
fn a_spell_chooses_one_creature_type_for_its_targets() {
    assert_eq!(checked(&CHOSEN_TYPE), Ok(()));
    for refused in [&CHOSEN_TWICE, &CHOSEN_COLOR, &CHOSEN_MODE] {
        assert!(matches!(checked(refused), Err(Malformed::NotYet(_))));
    }
}
