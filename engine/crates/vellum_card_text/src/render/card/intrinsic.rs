//! The intrinsic mana ability of a basic land type, whose line changes with the subtype.

use crate::render::Ctx;
use crate::render::words::mana_set;
use crate::{Ability, AbilityKind, ManaSet};

/// Whether `ability` is the intrinsic "{T}: Add [mana]" of the basic land types in `lost_bits`,
/// which changes with the subtype ([CR 305.6]).
///
/// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
pub(super) fn adds_lost_intrinsic_mana(ability: &Ability, lost_bits: u8) -> bool {
    ability.kind() == AbilityKind::Mana
        && ability.only_if_you_control().is_none()
        && ability.spend().is_none()
        && ability.produces().amount == 1
        && ability.produces().colors == lost_bits
}

/// The line of that ability for the types gained instead.
pub(super) fn intrinsic_line(ctx: &mut Ctx, ability: &Ability, gained_bits: u8) -> String {
    let gained = ManaSet {
        colors: gained_bits,
        amount: 1,
    };
    format!(
        "{}: Add {}.",
        ctx.cost_text(ability.cost()),
        mana_set(gained)
    )
}
