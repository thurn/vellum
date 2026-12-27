//! Matching a permanent untapping in the untap step and attachments moving onto or off it.
//!
//! Implements: none. The trigger module declares the rules of trigger events (see CR 603.2).

use vellum_card::{Filter, Objects};
use vellum_kernel::Number as _;
use vellum_kernel::listener::ClassifiedTrigger;

use super::subject::MatchSubject;
use crate::bitboard::Bitboard;
use crate::card::Words;
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, MatchedEvent};
use crate::state::{ObjectRef, PendingTrigger, State, TriggerInfo};
use crate::table::GameTable;

/// Matches the active player's permanents in `tapped` that are untapped now, which all untapped
/// together (see [CR 502.3]: "Then they untap them all simultaneously"), as one event. One that a
/// stun counter or an effect kept tapped is not among them, and with none there is no event.
/// Called only in a game with an ability that listens for it.
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
#[cold]
#[inline(never)]
pub(crate) fn untapped_together<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    tapped: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let permanents = tapped.filter(|slot| !s.object(slot).is_tapped());
    if permanents.is_empty() {
        return Ok(());
    }
    let player = s.turn().active();
    super::match_kind(s, t, &MatchedEvent::UntappedInStep { player, permanents })
}

/// Whether a "you untap one or more ... during your untap step" trigger fires on `permanents`,
/// which `player` untapped together: once if the subject accepts any, with how many it accepts
/// as its amount, each token of a stack one (see [CR 603.2c]): "An ability triggers only once
/// each time its trigger event occurs."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn untapped_in_step<L: Layout>(
    subject: &MatchSubject<'_, L>,
    player: Seat,
    permanents: Bitboard<L::Slot>,
    words: impl FnOnce() -> Words,
) -> Result<Option<TriggerInfo<L>>, Full> {
    let (s, words) = (subject.state, words());
    let count = permanents
        .filter(|slot| subject.matches(s.object_ref(slot), || words))
        .fold(0_u64, |sum, slot| sum.saturating_add(s.multiplicity(slot)));
    if count == 0 {
        return Ok(None);
    }
    let count = L::Count::try_from_u64(count).ok_or(Full::here())?;
    Ok(Some(TriggerInfo::new(None, player, count)))
}

/// Whether a trigger fires as `attachment` becomes attached to or unattached from `host`
/// ([CR 603.2e]): "Some trigger events use the word “becomes” (for example, “becomes attached” or
/// “becomes blocked”). These trigger only at the time the named event happens—they don’t trigger
/// if that state already exists or retrigger if it persists." So the two mana values are compared
/// now, and never again. The trigger's object is the host, and its player who controls that.
///
/// [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
#[cold]
#[inline(never)]
pub(super) fn attachment_changed<L: Layout>(
    subject: &MatchSubject<'_, L>,
    classified: &ClassifiedTrigger,
    attachment: ObjectRef<L>,
    host: ObjectRef<L>,
    words: impl FnOnce() -> Words,
) -> Option<TriggerInfo<L>> {
    let (s, t) = (subject.state, subject.table);
    let words = words();
    if !subject.matches(attachment, || words) {
        return None;
    }
    let fires = if let ClassifiedTrigger::BecomesAttached {
        to,
        no_greater_mana_value,
    } = *classified
    {
        // "Becomes attached to this creature" is the permanent the ability is on.
        let accepted = if *to == Filter::OneOf(&Objects::This) {
            subject.source == Some(host.slot)
        } else {
            to.matches(s, t, host.slot, subject.controller, &words)
        };
        accepted
            && (!no_greater_mana_value
                || s.mana_value(t, host.slot) <= s.mana_value(t, attachment.slot))
    } else {
        matches!(classified, ClassifiedTrigger::BecomesUnattached)
    };
    fires.then(|| TriggerInfo::new(Some(host), s.controller(host.slot), L::Count::ZERO))
}

/// Whether a trigger fires as `attachment` enters attached to a permanent `to` accepts
/// ([`vellum_card::TriggerEvent::EntersAttached`]). Triggers are matched as the move finishes, before
/// anything can move the attachment (see CR 603.2). The trigger's object is that permanent, and its
/// player who controls it.
#[cold]
#[inline(never)]
pub(super) fn fires_entering_attached<L: Layout>(
    subject: &MatchSubject<'_, L>,
    attachment: ObjectRef<L>,
    to: &Filter,
    words: impl FnOnce() -> Words,
) -> Option<TriggerInfo<L>> {
    let (s, t) = (subject.state, subject.table);
    let host = s.object(attachment.slot).attached_to()?;
    let words = words();
    (subject.matches(attachment, || words) && to.matches(s, t, host, subject.controller, &words))
        .then(|| TriggerInfo::new(Some(s.object_ref(host)), s.controller(host), L::Count::ZERO))
}

/// Has `pending`, an ability that triggered as `e` attached an Aura or Equipment, carry that
/// attachment beside the permanent it is on: "for as long as that Aura is attached to it"
/// ([`vellum_card::Objects::Carried`]).
#[cold]
#[inline(never)]
pub(super) fn carry_attachment<L: Layout>(
    s: &mut State<L>,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
) -> Result<(), Full> {
    if let &MatchedEvent::Attachment {
        attachment,
        attaching: true,
        ..
    } = e
    {
        pending.info = s.carry_beside(pending.info, attachment)?;
    }
    Ok(())
}

/// Matches the abilities that trigger as the permanent in `attachment`, just attached by an
/// effect, becomes attached to the one in `host`, with the layer results brought up to date:
/// what the attachment changes about its host is already so.
#[cold]
#[inline(never)]
pub(crate) fn attached<L: Layout>(
    game: &mut Game<'_, L>,
    attachment: L::Slot,
    host: L::Slot,
) -> Result<(), Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    match_attachment(game.state, game.table, attachment, host, true)
}

/// Matches the abilities that trigger as the permanent in `attachment`, which just entered,
/// becomes attached to what it entered attached to, if that is a permanent. An Aura may also
/// enter attached to a player or to a card in a graveyard.
#[cold]
#[inline(never)]
pub(super) fn entered_attached<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    attachment: L::Slot,
) -> Result<(), Full> {
    match s.object(attachment).attached_to() {
        Some(host) if s.permanent_at(host).is_some() => {
            match_attachment(s, t, attachment, host, true)
        }
        _ => Ok(()),
    }
}

/// Match before changing the attachment or its host ([CR 603.10c]): "Abilities that trigger
/// specifically when an object becomes unattached look back in time." The host's object
/// reference stays on the trigger even if the same card returns (see CR 400.7).
///
/// [CR 603.10c]: https://yawgatog.com/resources/magic-rules/#R60310c
pub(crate) fn unattaching<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    attachment: L::Slot,
) -> Result<(), Full> {
    if t.listens_anywhere().hears(EventKind::BecomesUnattached)
        && let Some(host) = s.object(attachment).attached_to()
        && s.permanent_at(host).is_some()
    {
        match_attachment(s, t, attachment, host, false)?;
    }
    Ok(())
}

/// Visit each attachment once, even if both permanents leave together (see [CR 701.3d]):
/// "this includes if that Aura, Equipment, or Fortification leaves the battlefield, the object
/// leaves the zone it was in, or that player leaves the game."
///
/// [CR 701.3d]: https://yawgatog.com/resources/magic-rules/#R7013d
#[cold]
#[inline(never)]
pub(super) fn leaving<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    left: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if left.is_empty() {
        return Ok(());
    }
    for i in 0..s.battlefield().len() {
        let attachment = s.battlefield()[i];
        if let Some(host) = s.object(attachment).attached_to()
            && (left.contains(attachment) || left.contains(host))
            && s.permanent_at(host).is_some()
        {
            match_attachment(s, t, attachment, host, false)?;
        }
    }
    Ok(())
}

fn match_attachment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    attachment: L::Slot,
    host: L::Slot,
    attaching: bool,
) -> Result<(), Full> {
    let e = MatchedEvent::Attachment {
        attaching,
        attachment: s.object_ref(attachment),
        host: s.object_ref(host),
    };
    super::match_built(s, t, &e)
}
