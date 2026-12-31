//! Which spells may say what mana pays for their {X}, and what a cost with an X may hold.
//!
//! Implements: none. Checks whether the engine supports the costs in a card definition.

use vellum_card::mana::Hybrid;
use vellum_card::{AbilityKind, Colors, CostPart, Face, Measure};

use super::Unpayable;

/// Whether `part` is the "Spend only [color] mana on X.", or the same of two colors, of a spell of
/// `face` that the casting steps obey. One restriction governs every {X} of the mana cost (see
/// CR 107.3a). The steps read no {X} of a casting option for it, and a modal spell chooses its modes by
/// a total that doesn't have it. A color whose mana spent on X the spell counts is one of the two.
///
/// A kicker's one {X} may also ask for one mana of each of several colors
/// ([`CostPart::SPEND_ONE_OF_EACH_COLOR_ON_X`]) where the spell has no other {X}.
pub(super) fn pays(face: &Face, part: &CostPart) -> bool {
    let is_restriction = |part: &&CostPart| {
        matches!(
            part,
            CostPart::SpendOnlyOnX(_) | CostPart::SpendOnlyOnXColors(_)
        )
    };
    let modal = |ability: &vellum_card::Ability| {
        ability.kind() == AbilityKind::Spell && ability.modes().is_some()
    };
    // Each {X} that two colors may pay for is reserved as a hybrid symbol of the two.
    let two = |colors: Colors| {
        Hybrid::pair(colors.0).is_some()
            && (face.color_counted_on_x()).is_none_or(|color| colors.0 & 1 << color.index() != 0)
    };
    if *part == CostPart::SPEND_ONE_OF_EACH_COLOR_ON_X {
        let with_x = |option: &&vellum_card::CastingOption| option.cost().x > 0;
        let mut options = face.casting.iter().filter(with_x);
        return face.cost.x == 0
            && !face
                .additional_cost
                .iter()
                .any(|part| is_restriction(&part))
            && options.next().is_some_and(|option| {
                option.spends_one_of_each_color_on_x() && option.cost().x == 1
            })
            && options.next().is_none()
            && !face.abilities.iter().any(modal);
    }
    is_restriction(&part)
        && !matches!(part, CostPart::SpendOnlyOnXColors(colors) if !two(*colors))
        && face.cost.x > 0
        && face.additional_cost.iter().filter(is_restriction).count() == 1
        && !(face.casting.iter())
            .any(|option| option.cost().x > 0 || option.parts().iter().any(|p| is_restriction(&p)))
        && !face.abilities.iter().any(modal)
}

/// Whether nothing else in `cost` takes objects beside its part paid with exactly X of them
/// ([`Measure::ExactlyX`]) or with total mana value X ([`Measure::TotalManaValueX`]). X is
/// bounded by the objects that could pay that part, so no other part may take some of them, or
/// as many of others.
pub(super) fn one_exactly_x(cost: &vellum_card::Cost) -> Result<(), Unpayable> {
    let Some((_, exactly)) = cost.exactly_x() else {
        return Ok(());
    };
    let takes = |part: &&CostPart| {
        if let CostPart::Chosen(_, chosen) = part {
            matches!(chosen.measure, Measure::ExactlyX | Measure::TotalManaValueX)
                || chosen.zone == exactly.zone
        } else {
            matches!(part, CostPart::Materials(_))
        }
    };
    match cost.parts().iter().filter(takes).nth(1) {
        Some(part) => Err(Unpayable::Part(*part)),
        None => Ok(()),
    }
}
