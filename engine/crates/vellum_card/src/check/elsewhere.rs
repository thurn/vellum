//! Static abilities with a continuous effect that work in a zone other than the battlefield, with
//! [`crate::Ability::in_zones`] ([CR 113.6b]): "An ability that states which zones it functions in
//! functions only from those zones."
//!
//! [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b

use super::{Checked, LayerSpec, Malformed, Modification, Objects, Zone};
use crate::{Ability, AbilityKind, Face, ZoneSet};

/// Whether the engine applies `layer`, the continuous effect of `ability`, where the ability works.
/// In a graveyard it is about the permanents a filter accepts, in one part: "As long as this card
/// is in your graveyard and you control an Island, creatures you control have flying." On the stack
/// it gives its own spell triggered abilities that work there: "This spell has cascade as long as
/// there are four or more card types among cards in your graveyard." Or it is about permanents, as
/// one in a graveyard is: "As long as this is on the stack, each creature has [ability]."
pub(super) const fn layer(ability: &Ability, face: &Face, layer: &LayerSpec) -> Checked {
    let zones = ability.zones();
    if zones.contains(Zone::Battlefield) {
        return Ok(());
    }
    let of_permanents = matches!(
        layer.affected,
        Objects::All {
            zone: Zone::Battlefield,
            ..
        }
    ) && layer.modifications.len() == 1;
    let applies = if is_only(zones, ZoneSet::GRAVEYARD) {
        of_permanents
    } else {
        is_only(zones, ZoneSet::STACK)
            && (of_permanents
                || matches!(layer.affected, Objects::This)
                    && gives_triggers(face, layer.modifications))
    };
    if applies {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "a static ability with this continuous effect that works off the battlefield",
        ))
    }
}

const fn is_only(zones: ZoneSet, only: ZoneSet) -> bool {
    zones.includes(only) && only.includes(zones)
}

/// Whether each of `modifications` gives a triggered ability of `face` that works on the stack.
const fn gives_triggers(face: &Face, modifications: &[Modification]) -> bool {
    let mut i = 0;
    while i < modifications.len() {
        let Modification::Grant(grant) = &modifications[i] else {
            return false;
        };
        if grant.index() >= face.grants.len() {
            return false;
        }
        let given = &face.grants[grant.index()];
        if !matches!(given.kind(), AbilityKind::Triggered)
            || !is_only(given.zones(), ZoneSet::STACK)
        {
            return false;
        }
        i += 1;
    }
    true
}
