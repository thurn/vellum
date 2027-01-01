//! Whether a shield whose spell deals back what it prevents has a shape the engine keeps
//! ([`Prevention::NextTimeDealtBack`], [`Prevention::NextTimeDealtBackIf`]).

use super::super::Checked;
use super::names_only_a_type;
use crate::DamageInstruction;
use crate::check::Malformed;
use crate::effect::{Effect, Objects, Players, PreventSide, Prevention, Recipients};
use crate::filter::Filter;

/// It is an instruction of a spell, which deals the damage, and shields its controller or its one
/// target from any one source. The shield keeps no filter for the source to pass before its damage is
/// prevented. The filter of the damage dealt back is of the source alone, so it accepts the same
/// sources whoever reads it.
pub(super) const fn check(ability: &crate::Ability, effect: &Effect) -> Checked {
    if let Effect::Damage(DamageInstruction::PreventDamage {
        to,
        prevention,
        from: Some(Filter::Any),
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }) = effect
        && matches!(ability.kind(), crate::AbilityKind::Spell)
        && (matches!(to, Recipients::Players(Players::You)) || to_its_target(ability, to))
        && deals_back_for_a_type(*prevention)
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "damage dealt back to a source's controller except by a spell that protects you or its one target from any one source, whatever the source is or for sources of given characteristics",
        ))
    }
}

/// Whether `prevention` has damage dealt back for every source, or for those of a type or color.
const fn deals_back_for_a_type(prevention: Prevention) -> bool {
    if let Prevention::NextTimeDealtBackIf(source) = prevention {
        names_only_a_type(source)
    } else {
        true
    }
}

/// Whether `to` is the one target of `ability`, a player or a permanent.
const fn to_its_target(ability: &crate::Ability, to: &Recipients) -> bool {
    let [spec] = ability.targets() else {
        return false;
    };
    let its = if let Recipients::Both(Players::Target(player), Objects::Target(permanent)) = to {
        player.index() == 0 && permanent.index() == 0
    } else if let Recipients::Players(Players::Target(target))
    | Recipients::Permanents(Objects::Target(target)) = to
    {
        target.index() == 0
    } else {
        false
    };
    spec.count == 1 && its
}
