//! What an ability that names "the player or planeswalker it's attacking" records as it triggers on
//! one creature's attack or block ([`vellum_card::Recipients::AttackedBy`]), for a creature that
//! has left combat by the time the ability resolves.
//!
//! The trigger already holds the defending player (see CR 508.5), who is the player attacked. A
//! planeswalker or a battle attacked in their place is carried beside the creature.
//!
//! Implements: none. The combat module declares the rules of attacking (see CR 508.1b).

use vellum_card::Ability;

use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{AttackTarget, PendingTrigger, State};

/// Has `pending` carry the planeswalker or battle that the creature it triggered on attacks, if
/// its effect names whom that creature attacks. A creature whose planeswalker has left combat
/// attacks nobody, which the creature itself carried in that place says. Its caller tests first
/// that a card of the game asks (`Capability::NamesAttacked`).
#[cold]
#[inline(never)]
pub(super) fn carry<L: Layout>(
    s: &mut State<L>,
    ability: &Ability,
    pending: &mut PendingTrigger<L>,
) -> Result<(), Full> {
    let Some(attacker) = pending.info.object.filter(|_| ability.names_attacked()) else {
        return Ok(());
    };
    let instead = match s.object(attacker.slot).attack_target() {
        Some(AttackTarget::Planeswalker(slot) | AttackTarget::Battle(slot)) => slot,
        Some(AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_)) => attacker.slot,
        Some(AttackTarget::Player(_)) | None => return Ok(()),
    };
    pending.info = s.carry_attacked(pending.info, instead)?;
    Ok(())
}
