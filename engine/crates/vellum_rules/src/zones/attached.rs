//! Choosing what an Aura or Equipment card enters the battlefield attached to, where the effect
//! that puts it there says which permanents it may be
//! ([`Effect::PutOntoAttached`](vellum_card::Effect::PutOntoAttached)).
//!
//! Implements: CR 301.5e

use vellum_card::{Filter, Objects, Prompt, Purpose};
use vellum_kernel::Attachment;

use crate::card::Stop;
use crate::interpret::{Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Entry;
use crate::replacement::{Attaches, may_enter_attached};
use crate::state::Zone;

/// `entry` with what the one card `objects` names enters attached to: a permanent `host` accepts
/// that the card, as it would exist on the battlefield, can legally enchant or equip. The player
/// who puts it there chooses among them as the effect is applied (see CR 608.2d) and may not
/// decline. Nothing is a target, so hexproof and shroud allow it.
///
/// `None` if nothing enters: there is no such card, or it is an Aura that can enchant none of them
/// (see CR 303.4i), which stays where it is. An Equipment enters all the same ([CR 301.5e]): "If
/// an effect attempts to put an Equipment that isn’t also an Aura (see rule 303.4i) onto the
/// battlefield attached to either an object it can’t legally equip or an object that is undefined,
/// the Equipment enters the battlefield unattached." So does a card that is neither.
///
/// [CR 301.5e]: https://yawgatog.com/resources/magic-rules/#R3015e
#[cold]
#[inline(never)]
pub(super) fn entry<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    host: &'static Filter,
    entry: Entry<L>,
) -> Result<Option<Entry<L>>, Stop> {
    let Some(card) = run.elsewhere_than(objects, Zone::Battlefield).sole() else {
        return Ok(None);
    };
    let scene = run.scene();
    let named = scene.objects(Objects::All {
        zone: Zone::Battlefield,
        filter: *host,
    });
    // A card in a shared zone has no owner to enter under: it enters under the control of the
    // player who performs the instruction.
    let asked = if run.state().has_owner(card) {
        entry
    } else {
        Entry {
            controller: entry.controller.or(Some(run.taker())),
            ..entry
        }
    };
    let (game, resolution) = run.resolving();
    let (attaches, hosts) =
        may_enter_attached(game.state, game.table, game.sink, card, asked, named)?;
    if hosts.is_empty() {
        return Ok((attaches != Attaches::Aura).then_some(entry));
    }
    let purpose = if attaches == Attaches::Aura {
        Purpose::Enchant
    } else {
        Purpose::AttachTo
    };
    let about = crate::bitboard::Bitboard::single(card);
    let player = resolution.entry.controller();
    let hosts = crate::engine::collapse(game.state, hosts);
    let prompt = Prompt::new(purpose).most(1);
    let chosen = resolution.described_by(*host, |resolution| {
        choices::pick_prepared(game, resolution, player, hosts, prompt, about)
    })?;
    Ok(Some(Entry {
        attach: Some(Attachment::Object(chosen)),
        ..entry
    }))
}
