//! Whether the effect whose target is being announced would take the object from its
//! controller: what a client says of the choice.
//!
//! Implements: none. Describes a target choice; the parent module owns the rules.

use crate::card::{Takes, TargetTone};
use crate::layout::Layout;
use crate::state::{CastStep, Pending, State, Zone};
use crate::table::GameTable;

use super::top;

/// Whether the effect whose target is being announced
/// ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c): "The player announces
/// their choice of an appropriate object or player for each target the spell requires") helps
/// or harms the target, read from the card vocabulary
/// ([`Ability::target_tone`](crate::card::Ability::target_tone)). Returns `None` when not
/// announcing a target or when the effect is neutral, mixed, or unrecognized.
pub fn target_tone<L: Layout>(s: &State<L>, t: &GameTable) -> Option<TargetTone> {
    let Pending::Casting(c) = *s.pending() else {
        return None;
    };
    if !matches!(c.step, CastStep::TargetCount | CastStep::Target { .. }) {
        return None;
    }
    let entry = s.stack().last()?;
    let ability = entry.ability_in(t)?;
    #[expect(
        clippy::disallowed_methods,
        reason = "reads the stack entry's own printed face to classify Aura and Equipment static abilities"
    )]
    let face = Some(t.def(entry.card()).face(entry.face()));
    if let Some(modal) = ability.modes() {
        let picks = s.entry_modes(entry);
        modal
            .target(picks, c.spec)
            .and_then(|(mode, spec)| mode.ability().target_tone(spec, face))
    } else {
        ability.target_tone(c.spec, face)
    }
}

/// Whether the effect whose target is being announced
/// ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c): "The player announces
/// their choice of an appropriate object or player for each target the spell requires") would
/// take the object in `slot` from its controller, were it chosen
/// ([`Ability::takes_target`](crate::card::Ability::takes_target)): a permanent removed from
/// the battlefield, or a spell countered
/// (see [CR 701.6a](https://yawgatog.com/resources/magic-rules/#R7016a): "To counter a spell or
/// ability means to cancel it, removing it from the stack. It doesn't resolve and none of
/// its effects occur. A countered spell is put into its owner's graveyard."). This describes
/// the choice: it neither runs the effect nor says whether the object is a legal target.
pub fn target_takes<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let Pending::Casting(c) = *s.pending() else {
        return false;
    };
    let announcing = matches!(c.step, CastStep::TargetCount | CastStep::Target { .. });
    let ability = s.stack().last().and_then(|entry| entry.ability_in(t));
    let how = match s.object(slot).zone() {
        Zone::Battlefield => Takes::Removal,
        Zone::Stack => Takes::Counter,
        Zone::Library
        | Zone::Hand
        | Zone::Graveyard
        | Zone::Exile
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Outside
        | Zone::Ante
        | Zone::Command => return false,
    };
    announcing
        && ability.is_some_and(|ability| {
            if let Some(modal) = ability.modes() {
                let entry = top(s);
                let picks = s.entry_modes(entry);
                modal
                    .target(picks, c.spec)
                    .is_some_and(|(mode, spec)| mode.ability().takes_target(spec, how))
            } else {
                ability.takes_target(c.spec, how)
            }
        })
}
