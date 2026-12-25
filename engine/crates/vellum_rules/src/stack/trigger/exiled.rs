//! Matches "whenever one or more cards are put into exile from [zones]" against the
//! cards of one event, before they move.
//!
//! Implements: none. Matches triggers under the rules declared by its parent module.

use vellum_kernel::Number as _;

use super::subject::MatchSubject;
use super::times::Caused;
use crate::card::{TriggerEvent, Words};
use crate::filter::is_for;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{State, TriggerInfo, Zone};
use crate::table::GameTable;

/// Matches each "one or more cards are put into exile from [zones]"
/// listener against all the cards of the batch that go to exile from the zones it names, before
/// any of them moves (see CR 603.10a), so a permanent exiled with them sees them all. The batch
/// is one occurrence of the event, from however many zones (see [CR 603.2c]): "An ability
/// triggers only once each time its trigger event occurs." A token is no card (see CR 111.6), but
/// a merged permanent that is one may have a card under it.
///
/// `exiled` gives each object of the batch that goes to exile and the zone it leaves. "Your
/// library" and "your graveyard" are the zones of the cards' owner, whoever exiles them
/// ([`super::graveyard::owner`]), and in the shared-deck format they are every player's.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn match_batched_exiles<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    exiled: &(impl Iterator<Item = (L::Slot, Zone)> + Clone),
) -> Result<(), Full> {
    if exiled.clone().next().is_none() {
        return Ok(());
    }
    super::visit_kind(s, t, EventKind::PutIntoExile, |s, trigger, of, words| {
        let TriggerEvent::PutIntoExile { from: zones } = trigger.event else {
            return Ok(());
        };
        let source = of.source.map(|source| source.slot);
        for (slot, from) in exiled.clone() {
            let is_card = |slot| !s.object(slot).is_token();
            if !zones.contains(from) || !(is_card(slot) || s.pile(slot).any(is_card)) {
                continue;
            }
            let subject = MatchSubject {
                state: s,
                table: t,
                subject: &trigger.subject,
                source,
                controller: of.controller.seat(),
            };
            let object = s.object_ref(slot);
            let you = of.controller.seat();
            if !super::graveyard::owner(s, object, you, true)
                .is_some_and(|owner| is_for(&trigger.whose, owner, you))
            {
                continue;
            }
            if !subject.matches(object, || {
                words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)))
            }) {
                continue;
            }
            let player = s.controller(slot);
            let info = TriggerInfo::new(Some(object), player, L::Count::ZERO);
            if super::zone_batch::queue_batched_zone_trigger(
                s,
                t,
                of,
                info,
                words,
                Caused::Otherwise,
            )? {
                if let Some(permanent) = s.permanent(object) {
                    s.record_last_known(permanent)?;
                }
                break;
            }
        }
        Ok(())
    })
}
