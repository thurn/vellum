//! A destruction replaced by the effect of a permanent attached to what would be destroyed
//! ([`Replaced::Destroyed`]): "If enchanted land would be destroyed, instead sacrifice this Aura and
//! that land gains indestructible until end of turn." It is one of the effects that compete to
//! replace the destruction, with umbra armor, shield counters and regeneration
//! ([`super::umbra_armor`]).
//!
//! Implements: none. Finds these effects and carries them out (see CR 614.1a).

use vellum_card::{Objects, Replaced, Replacement, Rewrite};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Ability;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::state::{AbilityRef, ObjectRef, State, TriggerInfo, TriggeredAbility};
use crate::table::GameTable;

/// An effect that replaces the destruction of `host`, kept from its choice until it is done.
#[derive(Clone, Copy)]
pub(super) struct Instead<L: Layout> {
    host: ObjectRef<L>,
    of: AbilityRef<L, TriggeredAbility>,
}

/// The permanents attached to the one in `host` whose ability replaces its destruction now.
pub(super) fn attached<L: Layout>(s: &State<L>, t: &GameTable, host: L::Slot) -> Bitboard<L::Slot> {
    (s.battlefield().iter().copied())
        .filter(|&p| s.object(p).attached_to() == Some(host))
        .filter(|&p| super::statics(s, t, p, replaces).next().is_some())
        .collect()
}

/// The effect of the permanent in `slot`, attached to the one in `host`, that replaces the
/// destruction of its host, if it has one.
pub(super) fn of_attached<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    host: L::Slot,
    slot: L::Slot,
) -> Option<Instead<L>> {
    let (place, ability, ()) = super::statics(s, t, slot, replaces).next()?;
    crate::coverage::hit(ability);
    let (card, face, ability) = super::ability_card(s, t, slot, place);
    let of = AbilityRef {
        source: Some(s.object_ref(slot)),
        card,
        face,
        ability: TriggeredAbility::own(ability),
        controller: s.controller(slot).into(),
    };
    let host = s.object_ref(host);
    Some(Instead { host, of })
}

/// Whether a replacement is of the destruction of what its permanent is attached to.
fn replaces(_: &'static Ability, r: &'static Replacement) -> Option<()> {
    matches!(r.replaces, Replaced::Destroyed(Objects::AttachedTo)).then_some(())
}

/// Whether the permanent in `slot` has an ability that regenerates it each time it would be
/// destroyed ([`Rewrite::Regenerate`]).
pub(super) fn regenerates_itself<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let mut own = super::statics(s, t, slot, |_, r| {
        (r.rewrite == Rewrite::Regenerate).then_some(())
    });
    own.next().is_some_and(|(_, ability, ())| {
        crate::coverage::hit(ability);
        true
    })
}

/// Does what `instead` says, about the permanent that would have been destroyed.
pub(super) fn carry_out<L: Layout>(
    game: &mut Game<'_, L>,
    instead: Instead<L>,
) -> Result<(), Full> {
    let you = instead.of.controller.seat();
    let info = TriggerInfo::new(Some(instead.host), you, L::Count::ZERO);
    super::exiled_by::carry_out(game, instead.of, info)
}
