//! The triggered abilities that effects gave cards in exile
//! ([`vellum_card::KeywordEffect::GainInExile`]), which no face of the card lists.
//!
//! Implements: none. Finds listeners for the matching that the parent module declares.

use super::other_zones::Visit;
use crate::bitboard::Bitboard;
use crate::card::FaceAbility;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{AbilityController, AbilityRef, State, TriggeredAbility, Zone};
use crate::table::{Capability, GameTable};
use vellum_kernel::listener::exiled_kind;

/// The cards in exile that an effect gave an ability. A game with no such effect asks one
/// capability.
#[inline]
pub(super) fn holders<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    if t.can(Capability::GivesExiledTriggers) {
        s.cards_given_abilities(t, s.in_zone(Zone::Exile))
    } else {
        Bitboard::EMPTY
    }
}

/// Visits the abilities that effects gave the card in `slot`, if it is in exile, that listen to
/// events of kind `k`, in the order the card gained them. Each is the card's, as one it prints
/// would be, and each instance triggers (see [CR 113.2c]): "If an object has multiple instances of
/// the same ability, each instance functions independently."
///
/// [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
#[cold]
#[inline(never)]
pub(super) fn visit<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    slot: L::Slot,
    controller: AbilityController<L>,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    if s.object(slot).zone() != Zone::Exile {
        return Ok(());
    }
    let source = Some(s.object_ref(slot));
    for i in 0u8.. {
        let Some(grant) = s.card_grant(t, slot, i) else {
            break;
        };
        let ability = grant.ability(t);
        let Some(trigger) = ability
            .trigger()
            .filter(|_| exiled_kind(ability) == Some(k))
        else {
            continue;
        };
        let (face, index) = grant.printed(t);
        let of = AbilityRef {
            source,
            card: grant.card,
            face,
            ability: TriggeredAbility::of(FaceAbility::Grant(index)),
            controller,
        };
        visit(s, trigger, of, None)?;
    }
    Ok(())
}
