//! What a creature returned to pay a cost was attacking, which the permanent its cost puts onto
//! the battlefield attacks (see CR 702.49c, ninjutsu, and see CR 702.190b, sneak).
//!
//! Implements: none. Records a fact of a payment for `moving`, its sibling module.

use super::super::steps::top;
use crate::bitboard::Bitboard;
use crate::card::{Behavior, CastingKind};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// Has the object that the spell or ability on top of the stack puts onto the battlefield
/// attacking remember what the creature its cost returns, among `objects`, is attacking. Read
/// before the creature moves, since it is a new object in its owner's hand with no combat role
/// (see CR 400.7).
///
/// For an ability, that is its source in its owner's hand or command zone (see [CR 702.49d]),
/// which the ability puts onto the battlefield attacking the same one (see [CR 702.49c]): "The
/// creature put onto the battlefield with the ninjutsu ability enters attacking the same player,
/// planeswalker, or battle as the creature that was returned to its owner's hand."
///
/// For a permanent spell cast for its sneak cost, it is the spell itself (see [CR 702.190b]):
/// "A permanent spell whose sneak cost was paid enters the battlefield tapped and attacking
/// (see rule 506.3a). It will be attacking the same player, planeswalker, or battle as the
/// creature that was returned to its owner’s hand to pay the sneak cost of the spell that
/// became that permanent."
///
/// [CR 702.49c]: https://yawgatog.com/resources/magic-rules/#R70249c
/// [CR 702.49d]: https://yawgatog.com/resources/magic-rules/#R70249d
/// [CR 702.190b]: https://yawgatog.com/resources/magic-rules/#R702190b
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the casting options of the face the spell is cast with"
)]
pub(super) fn remember_attacked<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let entry = top(s);
    let enters_attacking = if let Some(spell) = entry.spell() {
        let face = t.def(entry.card()).face(entry.face());
        let sneak = !face.is_instant_or_sorcery()
            && entry
                .costs()
                .kinds(face, t.keyed_grants())
                .contains(CastingKind::Sneak);
        sneak.then_some(spell.slot)
    } else {
        let ability = entry.ability_in(t);
        let ninjutsu = ability.is_some_and(|ability| {
            matches!(ability.body(), Behavior::Data(effect) if effect.enters_attacking_what_cost_attacked())
        });
        entry
            .source()
            .filter(|source| {
                let zone = s.object(source.slot).zone();
                ninjutsu
                    && matches!(zone, Zone::Hand | Zone::Command)
                    && ability.is_some_and(|a| a.zones().contains(zone))
            })
            .map(|source| source.slot)
    };
    let Some(enters) = enters_attacking else {
        return Ok(());
    };
    // Ninjutsu and sneak return one creature, and no cost that enters attacking returns more.
    let target = s
        .each_token(objects)
        .sole()
        .and_then(|slot| s.object(slot).attack_target());
    match target {
        Some(target) => s.remember_cost_attacked(enters, target),
        None => Ok(()),
    }
}
