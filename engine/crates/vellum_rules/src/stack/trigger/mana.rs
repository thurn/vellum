//! Trigger matching for tapping a permanent for mana ([`crate::card::TriggerEvent::TappedForMana`]),
//! for a mana ability resolving ([`crate::card::TriggerEvent::ManaAbilityResolves`]), and queueing what triggers as a spell is cast with a permanent's mana.
//!
//! Implements: none. Matches tapping a permanent for mana against listeners (see CR 106.12).

use super::match_kind;
use vellum_kernel::Number as _;

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::{ObjectRef, PendingTrigger, State};
use crate::table::GameTable;

/// Matches `player` tapping `object` for mana — activating a mana ability of `object` whose cost
/// includes `{T}` that resolves and produces mana (see [CR 106.12a]: "An ability that triggers
/// whenever a permanent 'is tapped for mana' or is tapped for mana of a specified type triggers
/// whenever such a mana ability resolves and produces mana or the specified type of mana.").
///
/// Callers test `t.listens_anywhere().hears(EventKind::TappedForMana)` first so games with no
/// such trigger pay only that test.
///
/// [CR 106.12a]: https://yawgatog.com/resources/magic-rules/#R10612a
#[cold]
#[inline(never)]
pub(crate) fn tapped_for_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
    player: Seat,
    kinds: u8,
) -> Result<(), Full> {
    let event = MatchedEvent::TappedForMana {
        object,
        player,
        kinds,
    };
    match_kind(s, t, &event)
}

/// Matches a mana ability of `object`, a permanent, resolving and producing `amount` mana.
/// Callers test `t.listens_anywhere().hears(EventKind::ManaAbilityResolved)` first.
#[cold]
#[inline(never)]
pub(crate) fn mana_ability_resolved<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
    amount: u64,
) -> Result<(), Full> {
    let amount = L::Count::try_from_u64(amount).ok_or(Full::here())?;
    match_kind(s, t, &MatchedEvent::ManaAbilityResolved { object, amount })
}

/// Queues `pending`, an ability of a permanent that triggered as a spell was cast with that
/// permanent's mana ([`vellum_card::Rider::WheneverCast`]), once and as often again as an effect
/// has it trigger ([`super::times::additional`]).
pub(crate) fn queue_again<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: PendingTrigger<L>,
) -> Result<(), Full> {
    let again = super::times::additional(s, t, &pending.of, || super::times::Caused::Otherwise);
    for _ in 0..=again {
        super::queue(s, t, pending)?;
    }
    Ok(())
}
