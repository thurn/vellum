//! Cards put onto the battlefield transformed and attached to what the effect names
//! ([`Effect::ReturnTransformedAttached`](vellum_card::Effect::ReturnTransformedAttached)).
//!
//! Implements: none. Coordinates with its parent module, which declares transformed entries.

use vellum_card::{Objects, Recipients, TransformedAttached};
use vellum_kernel::Attachment;

use super::{enter, turned_entry};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Entry;
use crate::replacement::{Attaches, may_enter_attached_to};
use crate::state::Zone;

/// Returns the cards `how` names transformed under one player's control, attached to the player or
/// permanent it names. The outcome is the permanents that entered. An Aura that can't enchant the
/// host, or whose host is gone, stays where it is (see [CR 303.4i]): "the Aura remains in its
/// current zone". An Equipment that can't be attached to it enters unattached (see
/// [CR 301.5e]), as does a card that is neither.
///
/// [CR 301.5e]: https://yawgatog.com/resources/magic-rules/#R3015e
/// [CR 303.4i]: https://yawgatog.com/resources/magic-rules/#R3034i
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    how: TransformedAttached,
) -> Result<Outcome<L>, Full> {
    let Some(controller) = run.scene().players(how.under).sole() else {
        return Ok(Outcome::NOTHING);
    };
    let host = host(run, how.to);
    let cards = run.elsewhere_than(how.cards, Zone::Battlefield);
    let taker = run.taker();
    for &slot in run.in_game_order(cards)?.iter() {
        let card = run.state().object_ref(slot);
        let game = run.game();
        let under = Entry {
            controller: Some(controller),
            ..Entry::default()
        };
        let Some(entry) = turned_entry(game, taker, card, under) else {
            continue;
        };
        let (attaches, allowed) =
            may_enter_attached_to(game.state, game.table, game.sink, slot, entry, host)?;
        if attaches == Attaches::Aura && !allowed {
            continue;
        }
        let attach = host.filter(|_| allowed);
        enter(game, card, Entry { attach, ..entry })?;
    }
    Ok(run.now_in(cards, Zone::Battlefield))
}

/// The one player or permanent on the battlefield that `to` names, if there is one.
fn host<L: Layout>(run: &Run<'_, '_, L>, to: Recipients) -> Option<Attachment<L::Slot>> {
    let scene = run.scene();
    let (players, objects) = match to {
        Recipients::Players(players) => (Some(players), None),
        Recipients::Permanents(objects) => (None, Some(objects)),
        Recipients::Both(players, objects) => (Some(players), Some(objects)),
        // The card definition check refuses it (`TransformedAttached::names_one_host`).
        Recipients::AttackedBy(_)
        | Recipients::PlayersWho(..)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => (None, None),
    };
    let player = players.and_then(|players| scene.players(players).sole());
    if let Some(player) = player {
        return Some(Attachment::Player(player));
    }
    let object = scene.objects(objects?);
    let object = if objects? == Objects::TriggeredOn {
        object.one_per_stack().sole()?
    } else {
        run.state().each_token(object).sole()?
    };
    (run.state().object(object).zone() == Zone::Battlefield).then_some(Attachment::Object(object))
}
