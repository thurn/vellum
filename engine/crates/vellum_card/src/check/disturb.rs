//! Disturb ([`CastingOption::Disturb`]), which both faces of a transforming card list.

use super::{Checked, Malformed};
use crate::cost::CastingOption;
use crate::definition::{CardDef, Face, Shape};
use crate::mana::ManaCost;

/// The first disturb cost `face` lists.
const fn cost(face: &Face) -> Option<ManaCost> {
    let mut i = 0;
    while i < face.casting.len() {
        if let CastingOption::Disturb(cost) = face.casting[i] {
            return Some(cost);
        }
        i += 1;
    }
    None
}

/// A card with disturb is a transforming card whose two faces list the same disturb cost
/// ([`Malformed::Disturb`]). See CR 702.146a: "“Disturb [cost]” means “You may cast this card
/// transformed from your graveyard by paying [cost] rather than its mana cost.”" The front face
/// prints it and the back face is the one cast for it ([`Face::casts_disturbed`]), so a card
/// that lists it on its front face alone could never be cast from a graveyard.
pub(super) const fn card(def: &CardDef) -> Checked {
    let transforming = matches!(def.shape, Shape::Transforming);
    let mut i = 0;
    while i < def.faces.len() {
        let agrees = match (cost(&def.faces[0]), cost(&def.faces[i])) {
            (None, None) => true,
            (Some(front), Some(other)) => transforming && front.is_same_as(&other),
            _ => false,
        };
        if !agrees {
            return Err(Malformed::Disturb);
        }
        i += 1;
    }
    Ok(())
}
