//! What a cost paid instead of the mana cost, and waterbending {X}, may stand beside.

use super::checked;
use crate::effect::build::{draw, permit_cast, target, you};
use crate::{
    Ability, CardDef, CastTerms, CastingOption, Cost, CostPart, Duration, Effect, Face, Filter,
    Malformed, ManaCost, Objects, TargetKind, TargetSpec, Types, Zone, mana,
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
    static BENT: Effect = permit(CastTerms::PLAIN.waterbending_mana_value());
    static BENT_FREE: Effect = permit(CastTerms::PLAIN.waterbending_mana_value().free());
    static BENT_TOO: Effect = permit(CastTerms::AIRBENT.waterbending_mana_value());
    const GOOD: &[Ability] = &[Ability::spell().target(&CARD).effect(&AIRBENT)];
    const BOTH: &[Ability] = &[Ability::spell().target(&CARD).effect(&FREE)];
    const BLUE: &[Ability] = &[Ability::spell().target(&CARD).effect(&COLORED)];
    for (effect, allowed) in [(&BENT, true), (&BENT_FREE, false), (&BENT_TOO, false)] {
        let abilities = Box::leak(Box::new([Ability::spell().target(&CARD).effect(effect)]));
        let expected = if allowed {
            Ok(())
        } else {
            Err(Malformed::CastInstead)
        };
        assert_eq!(checked(abilities), expected);
    }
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

/// "Ward—Waterbend {4}" and "unless you waterbend {2}" tap for all of their generic mana and
/// cost nothing else.
#[test]
fn a_waterbend_cost_paid_in_a_resolution_is_generic_mana_alone() {
    static DRAW: Effect = draw(you(), 1);
    const TWO: &[CostPart] = &[CostPart::waterbend(2)];
    for (cost, allowed) in [
        ("{2}", true),
        ("{3}", false),
        ("{2}{U}", false),
        ("{X}", false),
    ] {
        let cost = Cost::of(crate::mana::mana(cost), TWO);
        let ward = Box::leak(Box::new([Ability::ward(cost)]));
        let expected = if allowed {
            Ok(())
        } else {
            Err(Malformed::WardCost)
        };
        assert_eq!(checked(ward), expected, "ward {cost:?}");
        let effect = Box::leak(Box::new(crate::effect::build::unless(&DRAW, you(), cost)));
        let spell = Box::leak(Box::new([Ability::spell().effect(effect)]));
        let expected = if allowed {
            Ok(())
        } else {
            Err(Malformed::Cost)
        };
        assert_eq!(checked(spell), expected, "unless {cost:?}");
    }
}

/// "Choose a creature you control or a warped creature card you own in exile" names objects
/// that can be found before the spell resolves.
#[test]
fn a_cost_that_chooses_names_the_objects_of_zones() {
    const CREATURES: Objects = Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Types(Types::CREATURE),
    };
    const WARPED: Objects = Objects::All {
        zone: Zone::Exile,
        filter: Filter::Warped,
    };
    static EITHER: Objects = Objects::And(&CREATURES, &WARPED);
    static TARGET: Objects = Objects::And(&CREATURES, &target());
    static GOOD: [CostPart; 1] = [CostPart::choose(&EITHER)];
    static BAD: [CostPart; 1] = [CostPart::choose(&TARGET)];
    let check = |parts| {
        let face = Box::leak(Box::new(
            Face::EMPTY.types(Types::SORCERY).additional_cost(parts),
        ));
        CardDef {
            name: "Test",
            shape: crate::definition::Shape::Single,
            faces: std::slice::from_ref(face),
            tokens: &[],
        }
        .check()
    };
    assert_eq!(check(&GOOD), Ok(()));
    assert_eq!(check(&BAD), Err(Malformed::Choose));
}

#[test]
fn entering_tapped_needs_permission_to_play_the_card() {
    const TERMS: CastTerms = CastTerms::PLAIN.permanents_entering_tapped();
    assert_eq!(super::super::cast_terms(&TERMS), Err(Malformed::Permitted));
    assert_eq!(super::super::cast_terms(&TERMS.played()), Ok(()));
}
