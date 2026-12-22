//! What a cost paid instead of the mana cost, and waterbending {X}, may stand beside.

use super::checked;
use crate::effect::build::{draw, permit_cast, target, you};
use crate::{
    Ability, CardDef, CastTerms, CastingOption, Cost, CostPart, Duration, Effect, Face, Filter,
    Malformed, ManaCost, TargetKind, TargetSpec, mana,
};

/// A cast costs one thing instead of its mana cost, which is generic mana, or nothing.
#[test]
fn a_cost_paid_instead_is_generic_mana_and_not_free_too() {
    const fn permit(terms: CastTerms) -> Effect {
        permit_cast(you(), target(), Duration::EndOfTurn, terms)
    }
    static CARD: TargetSpec = TargetSpec::one(TargetKind::GraveyardCard, Filter::Any);
    static AIRBENT: Effect = permit(CastTerms::AIRBENT);
    static FREE: Effect = permit(CastTerms::AIRBENT.free());
    static COLORED: Effect = permit(CastTerms {
        instead: Some(mana("{1}{U}")),
        ..CastTerms::PLAIN
    });
    const GOOD: &[Ability] = &[Ability::spell().target(&CARD).effect(&AIRBENT)];
    const BOTH: &[Ability] = &[Ability::spell().target(&CARD).effect(&FREE)];
    const BLUE: &[Ability] = &[Ability::spell().target(&CARD).effect(&COLORED)];
    assert_eq!(checked(GOOD), Ok(()));
    assert_eq!(checked(BOTH), Err(Malformed::CastInstead));
    assert_eq!(checked(BLUE), Err(Malformed::CastInstead));
}

/// "Waterbend {X}" pays for an {X} of the mana cost beside it.
#[test]
fn waterbending_x_needs_an_x_in_the_mana_cost() {
    static DRAW: Effect = draw(you(), 1);
    const BEND: &[CostPart] = &[CostPart::waterbend_x()];
    const WITH_X: &[Ability] = &[Ability::activated(Cost::of(mana("{X}"), BEND)).effect(&DRAW)];
    const WITHOUT: &[Ability] = &[Ability::activated(Cost::of(mana("{3}"), BEND)).effect(&DRAW)];
    assert_eq!(checked(WITH_X), Ok(()));
    assert_eq!(checked(WITHOUT), Err(Malformed::GenericX));

    let cast_for = |cost: ManaCost| {
        let casting = Box::leak(Box::new([CastingOption::Additional { cost, parts: BEND }]));
        let face = Box::leak(Box::new(
            Face::EMPTY.types(crate::Types::SORCERY).casting(casting),
        ));
        CardDef {
            name: "Test",
            shape: crate::definition::Shape::Single,
            faces: std::slice::from_ref(face),
            tokens: &[],
        }
        .check()
    };
    assert_eq!(cast_for(mana("{X}")), Ok(()));
    assert_eq!(cast_for(mana("{2}")), Err(Malformed::GenericX));
}
