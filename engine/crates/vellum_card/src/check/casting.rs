//! What the check asks of a face's casting options and the conditions on them.

use super::{Checked, Malformed, Moved, Scope, Source};
use crate::{Ability, CastingOption, Face};

/// A face's restriction, its permission to be cast as though it had flash and its alternative
/// costs may refer only to facts available when casting begins (see CR 601.3). The
/// restriction and the permission precede all choices of costs.
pub(super) const fn conditions(face: &Face, has_source: bool) -> Checked {
    let scope = Scope {
        face,
        ability: &Ability::spell(),
        for_a_player: false,
        for_an_object: false,
        source: Source::of_ability(has_source),
        moved: Moved::NONE,
    };
    let as_it_is_cast = [face.cast_condition, face.flash_if];
    let mut i = 0;
    while i < as_it_is_cast.len() {
        if let Some(condition) = as_it_is_cast[i] {
            if condition.needs_a_resolution() || condition.names_paid() {
                return Err(Malformed::CastCondition);
            }
            if let Err(error) = (Scope {
                source: Source::ProposedSpell,
                ..scope
            })
            .condition(condition)
            {
                return Err(error);
            }
        }
        i += 1;
    }
    let mut option = 0;
    while option < face.casting.len() {
        if let CastingOption::Alternative {
            condition: Some(condition),
            ..
        } = face.casting[option]
            && let Err(malformed) = scope.condition(condition)
        {
            return Err(malformed);
        }
        option += 1;
    }
    Ok(())
}

/// Whether a face's casting options are within the vocabulary's limits: at most
/// [`crate::Castings::MOST`] of them, which a cast names by a bit each, at most two
/// [`CastingOption::Kicker`] entries (`Kicker [cost1] and/or [cost2]`), and megamorph or
/// disguise only on a creature card.
pub(super) const fn check_casting(face: &Face) -> Checked {
    if face.casting.len() > crate::Castings::MOST {
        return Err(Malformed::TooManyCastingOptions);
    }
    let mut kickers = 0u8;
    let mut i = 0;
    while i < face.casting.len() {
        if matches!(
            face.casting[i],
            CastingOption::Megamorph(_) | CastingOption::Disguise(_)
        ) && !crate::Types::CREATURE.minus(face.types).is_empty()
        {
            return Err(Malformed::FaceDownCost);
        }
        if matches!(face.casting[i], CastingOption::Kicker { .. }) {
            kickers += 1;
            if kickers > 2 {
                return Err(Malformed::Paid);
            }
        }
        i += 1;
    }
    Ok(())
}

#[test]
fn cast_conditions_cannot_read_this_permanent_even_inside_another_condition() {
    use crate::{CardDef, Condition, Objects, definition::Shape};
    static FACES: &[Face] =
        &[Face::EMPTY.cast_only_if(&Condition::Not(&Condition::OnBattlefield(Objects::This)))];
    let def = CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: FACES,
        tokens: &[],
    };
    assert_eq!(def.check(), Err(Malformed::CastCondition));
}

#[test]
fn a_face_lists_at_most_the_casting_options_a_cast_can_name() {
    use crate::{CardDef, definition::Shape, mana};
    const WARP: CastingOption = CastingOption::warp(mana("{U}"));
    static MOST: &[Face] = &[Face {
        casting: &[WARP; crate::Castings::MOST],
        ..Face::EMPTY
    }];
    static MORE: &[Face] = &[Face {
        casting: &[WARP; crate::Castings::MOST + 1],
        ..Face::EMPTY
    }];
    let def = |faces| CardDef {
        name: "Test",
        shape: Shape::Single,
        faces,
        tokens: &[],
    };
    assert_ne!(def(MOST).check(), Err(Malformed::TooManyCastingOptions));
    assert_eq!(def(MORE).check(), Err(Malformed::TooManyCastingOptions));
}
