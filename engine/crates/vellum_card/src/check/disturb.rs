//! Disturb ([`CastingOption::Disturb`]) and More Than Meets the Eye
//! ([`CastingOption::MoreThanMeetsTheEye`]), which both faces of a transforming card list.

use super::{Checked, Malformed};
use crate::continuous::Replaced;
use crate::cost::CastingOption;
use crate::definition::{CardDef, Face, Shape};
use crate::filter::Filter;
use crate::mana::ManaCost;

/// The first More Than Meets the Eye cost `face` lists if `converted`, and otherwise its first
/// disturb cost.
const fn cost(face: &Face, converted: bool) -> Option<ManaCost> {
    let mut i = 0;
    while i < face.casting.len() {
        if let CastingOption::Disturb(cost) = face.casting[i]
            && !converted
        {
            return Some(cost);
        }
        if let CastingOption::MoreThanMeetsTheEye(cost) = face.casting[i]
            && converted
        {
            return Some(cost);
        }
        i += 1;
    }
    None
}

/// Whether every face of `def` lists the same cost ([`cost`]), on a transforming card, or none
/// does.
const fn agrees(def: &CardDef, converted: bool) -> bool {
    let transforming = matches!(def.shape, Shape::Transforming);
    let mut i = 0;
    while i < def.faces.len() {
        let agrees = match (
            cost(&def.faces[0], converted),
            cost(&def.faces[i], converted),
        ) {
            (None, None) => true,
            (Some(front), Some(other)) => transforming && front.is_same_as(&other),
            _ => false,
        };
        if !agrees {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `face` replaces the move of every object of some name: a back face's "If [this] would
/// be put into a graveyard from anywhere" is about itself alone
/// ([`crate::phrases::exile_this_instead_of_graveyard`]).
const fn replaces_a_name(face: &Face) -> bool {
    let mut i = 0;
    while i < face.abilities.len() {
        if let Some(replacement) = face.abilities[i].replacement()
            && matches!(replacement.replaces, Replaced::PutInto(Filter::Named(_), _))
        {
            return true;
        }
        i += 1;
    }
    false
}

/// A card with disturb is a transforming card whose two faces list the same disturb cost
/// ([`Malformed::Disturb`]). See CR 702.146a: "“Disturb [cost]” means “You may cast this card
/// transformed from your graveyard by paying [cost] rather than its mana cost.”" The front face
/// prints it and the back face is the one cast for it ([`Face::casts_disturbed`]), so a card
/// that lists it on its front face alone could never be cast from a graveyard.
///
/// A card with More Than Meets the Eye does the same ([`Malformed::MoreThanMeetsTheEye`]). See
/// CR 702.162a: "“More Than Meets the Eye [cost]” means “You may cast this card converted by
/// paying [cost] rather than its mana cost.”"
///
/// No face of a card with disturb replaces the move of each object of a name
/// ([`Malformed::Disturb`]).
pub(super) const fn card(def: &CardDef) -> Checked {
    if !agrees(def, false) {
        return Err(Malformed::Disturb);
    }
    let mut i = 0;
    while i < def.faces.len() {
        if cost(&def.faces[i], false).is_some() && replaces_a_name(&def.faces[i]) {
            return Err(Malformed::Disturb);
        }
        i += 1;
    }
    if !agrees(def, true) {
        return Err(Malformed::MoreThanMeetsTheEye);
    }
    Ok(())
}
