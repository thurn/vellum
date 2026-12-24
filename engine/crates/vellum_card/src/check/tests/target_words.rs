//! "X target artifacts" ([`TargetSpec::exactly_x`]) is for a spell's own targets, and "with
//! different names" ([`TargetSpec::different`]) for a choice of several objects that may be
//! none. "This card's other abilities" ([`Modification::GrantOthers`]) needs a face that
//! lists them.

use super::checked;
use crate::ability::Ability;
use crate::check::Malformed;
use crate::continuous::{Duration, Modification};
use crate::cost::{CastingKind, CastingOption, Cost};
use crate::definition::{CardDef, Face, Shape};
use crate::effect::build::{modify, target};
use crate::effect::{Effect, Quality};
use crate::filter::Filter;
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
static NAMES: [Ability; 1] = [Ability::spell()
    .targeting(&[SIX.different(Quality::Name)])
    .effect(&TAP)];
static COLORS: [Ability; 1] = [Ability::spell()
    .targeting(&[SIX.different(Quality::Color)])
    .effect(&TAP)];
static ONE_NAME: [Ability; 1] = [Ability::spell()
    .targeting(&[TargetSpec::creature().different(Quality::Name)])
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
    assert_eq!(checked(&X_ACTIVATED), Err(Malformed::ExactlyX));
}

#[test]
fn several_objects_can_differ_in_a_quality_with_one_value() {
    assert_eq!(checked(&NAMES), Ok(()));
    assert_eq!(checked(&COLORS), Err(Malformed::Different));
    assert_eq!(checked(&ONE_NAME), Err(Malformed::Different));
}

#[test]
fn a_face_lists_the_other_abilities_it_grants() {
    assert_eq!(checked(&OTHERS), Err(Malformed::GrantOthers));
}
