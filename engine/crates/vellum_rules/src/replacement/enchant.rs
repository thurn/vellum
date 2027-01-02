//! What an Aura enchants when it enters the battlefield other than as a resolving Aura spell
//! ([CR 303.4f]): "If an Aura is entering the battlefield under a player's control by any means
//! other than by resolving as an Aura spell, and the effect putting it onto the battlefield
//! doesn't specify the object or player the Aura will enchant, that player chooses what it will
//! enchant as the Aura enters the battlefield. The player must choose a legal object or player
//! according to the Aura's enchant ability and any other applicable effects."
//!
//! Implements: CR 303.4f, CR 303.4g, CR 303.4i
//!
//! [CR 303.4f]: https://yawgatog.com/resources/magic-rules/#R3034f

use vellum_card::Prompt;
use vellum_card::prompt::Purpose;
use vellum_kernel::Attachment;
use vellum_kernel::query::Copiable;
use vellum_kernel::state::LastKnown;

use super::{answer, entering_values, selected_copy};
use crate::actions::attach;
use crate::bitboard::Bitboard;
use crate::card::{Subtype, Words};
use crate::continuous::layers;
use crate::decision::{Candidates, Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Entry, EntryChange, Sink};
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};
use crate::zones::tokens::answered;

/// What an object entering the battlefield as `entry` says, attached to nothing, enchants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Enchants<S> {
    /// It is no Aura.
    NotAnAura,
    /// The object or player its controller chose.
    Host(Attachment<S>),
    /// Nothing is legal for it to enchant, so it does not enter ([CR 303.4g]): "If an Aura is
    /// entering the battlefield and there is no legal object or player for it to enchant, the
    /// Aura remains in its current zone, unless that zone is the stack. In that case, the Aura
    /// is put into its owner's graveyard instead of entering the battlefield."
    ///
    /// [CR 303.4g]: https://yawgatog.com/resources/magic-rules/#R3034g
    Nothing,
}

/// What the object in `slot`, entering the battlefield as `entry` says with nothing it is to
/// enchant, enchants ([CR 303.4f]): its controller chooses, through `sink`'s record of answers,
/// a player or an object on the battlefield or in a graveyard that its enchant abilities allow. Whether it is an Aura, and what it may enchant, are asked of it
/// as it would exist on the battlefield ([`layers::entered`]): a new object, which no ability
/// of its own put anything onto the battlefield with. It is not a target, so a creature with
/// shroud may be chosen.
///
/// Only an object whose face up is an Aura's, or that the effect putting it there makes one, is
/// asked of the copy of the state that takes, so another permanent entering costs one test of its
/// face.
///
/// [`Full`] if the copy ran out of room, or as [`answer`] gives it.
///
/// [CR 303.4f]: https://yawgatog.com/resources/magic-rules/#R3034f
#[cold]
#[inline(never)]
pub(crate) fn enchants<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<Enchants<L::Slot>, Full> {
    let Some((objects, players)) = legal_hosts(s, t, sink, slot, entry)? else {
        return Ok(Enchants::NotAnAura);
    };
    if objects.is_empty() && players.is_empty() {
        return Ok(Enchants::Nothing);
    }
    let controller = super::entering::entering_player(s, slot, entry.controller);
    let prompt = Prompt::new(Purpose::Enchant).most(1);
    let mut options = Default::default();
    let decision = if players.is_empty() {
        Decision::objects(controller, DecisionKind::ChooseObject, objects, prompt)
    } else {
        for player in players.in_seat_order() {
            Queue::push(&mut options, Opt::Player(player))?;
        }
        Candidates::<L>::extend_options(&mut options, objects, |out, host| {
            out.push(Opt::Object(host))
        })?;
        Decision::options(controller, DecisionKind::ChooseObject, options, prompt)
    }
    .about(Bitboard::single(slot));
    let choice = answer(s, sink, &decision)?;
    let host = if players.is_empty() {
        answered::object(s, sink, &decision, choice)?.map(Attachment::Object)
    } else {
        let option = Some(answered::option(s, sink, &decision, choice)?);
        if let Some(Opt::Player(player)) = option {
            Some(Attachment::Player(player))
        } else if let Some(Opt::Object(slot)) = option {
            Some(Attachment::Object(slot))
        } else {
            None
        }
    };
    Ok(host.map_or(Enchants::Nothing, Enchants::Host))
}

/// Whether the object in `slot`, entering the battlefield as `entry` says with nothing it is to
/// enchant, is an Aura with no legal object or player to enchant, so that it will not enter
/// ([CR 303.4g]). Nobody is asked anything. It is asked before the choices made as the Aura
/// enters, which an Aura that stays where it is never makes.
///
/// [`Full`] if the copy ran out of room.
///
/// [CR 303.4g]: https://yawgatog.com/resources/magic-rules/#R3034g
#[inline]
pub(crate) fn has_nothing_to_enchant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<bool, Full> {
    Ok(legal_hosts(s, t, sink, slot, entry)?
        .is_some_and(|(objects, players)| objects.is_empty() && players.is_empty()))
}

/// The objects and the players an Aura may enchant.
type Hosts<S> = (Bitboard<S>, crate::PlayerSet);

/// The objects and players the object in `slot`, entering as `entry` says, may enchant, or
/// `None` if it is no Aura, asked of it as it would exist on the battlefield. See [`enchants`].
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
fn legal_hosts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<Option<Hosts<L::Slot>>, Full> {
    let copied = selected_copy(sink, slot);
    let face = entering_values(s, t, slot, entry, copied).face(t);
    let becomes = |change: EntryChange<L>| vellum_card::enters_as_aura(change.modifications);
    if !face.subtypes.read(&Words::NONE).contains(Subtype::Aura)
        && !entry.changed.is_some_and(becomes)
    {
        return Ok(None);
    }
    let found = layers::entered(s, t, slot, entry, copied, |copy| {
        if !t
            .subtypes()
            .has(Subtype::Aura)
            .of(copy.derived(slot).subtypes)
        {
            return None;
        }
        let mut within: Bitboard<L::Slot> = copy.in_zone(Zone::Battlefield);
        within |= copy.in_zone(Zone::Graveyard);
        within.remove(slot);
        let objects = within.filter(|host| attach::may_enchant(copy, t, slot, host));
        let players = if t.can(Capability::PlayerAttachments) {
            copy.players()
                .filter(|player| attach::may_enchant_player(copy, t, slot, player))
        } else {
            crate::PlayerSet::NOBODY
        };
        Some((objects, players))
    })?;
    Ok(found)
}

/// Whether the object in `slot`, entering the battlefield as `entry` says attached to the
/// object in `host` that the effect putting it there specifies, may enchant it, asked of it as
/// it would exist on the battlefield ([`layers::entered`]). An Aura that may not stays where it
/// is ([CR 303.4i]): "If an effect attempts to put an Aura onto the battlefield attached to either
/// an object or player it can't legally enchant or an object or player that is undefined, the
/// Aura remains in its current zone, unless that zone is the stack. In that case, the Aura is put
/// into its owner's graveyard instead of entering the battlefield. If the Aura is a token, it
/// isn't created." The host is no target, so hexproof and shroud allow it, and protection does
/// not (see CR 702.16c). An object that is no Aura may enter.
///
/// [`Full`] if the copy ran out of room.
///
/// [CR 303.4i]: https://yawgatog.com/resources/magic-rules/#R3034i
#[cold]
#[inline(never)]
pub(crate) fn may_enter_enchanting<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    slot: L::Slot,
    entry: Entry<L>,
    host: L::Slot,
) -> Result<bool, Full> {
    let copied = selected_copy(sink, slot);
    let present = s.object(host).zone() == Zone::Battlefield;
    let entry = Entry {
        attach: present.then_some(Attachment::Object(host)),
        ..entry
    };
    let found = layers::entered(s, t, slot, entry, copied, |copy| {
        if !t
            .subtypes()
            .has(Subtype::Aura)
            .of(copy.derived(slot).subtypes)
        {
            return None;
        }
        Some(present && attach::may_enchant(copy, t, slot, host))
    })?;
    Ok(found.unwrap_or(true))
}

/// Whether the object in `slot` is an Aura that could enchant one of the permanents `hosts`
/// ([`vellum_card::Filter::CouldEnchant`]). A card that is not on the battlefield is asked as it
/// would exist there under the control of `player`, who would put it there, as
/// [`may_enter_enchanting`] asks it when it is put there. If the copy that answers ran out of
/// room, the card counts as one that could: putting it there asks again, and reports [`Full`].
#[cold]
#[inline(never)]
pub(crate) fn could_enchant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    hosts: Bitboard<L::Slot>,
) -> bool {
    asked_as_entered(s, t, player, slot, &|s| {
        hosts.any(|host| attach::may_enchant(s, t, slot, host))
    })
}

/// [`could_enchant`] of a host that has left the battlefield, in `host` and as `row` says it last
/// existed (see [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last
/// known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn could_have_enchanted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (host, row): (L::Slot, &LastKnown<L>),
) -> bool {
    asked_as_entered(s, t, player, slot, &|s| {
        attach::could_have_enchanted(s, t, slot, (host, row))
    })
}

/// Whether the object in `slot` is an Aura that `could` accepts, asked of the state as it is if the
/// Aura is on the battlefield, and else of the state with the card put there under the control of
/// `player` ([`could_enchant`]).
fn asked_as_entered<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    could: &dyn Fn(&State<L>) -> bool,
) -> bool {
    let could =
        |s: &State<L>| (t.subtypes().has(Subtype::Aura)).of(s.derived(slot).subtypes) && could(s);
    if s.object(slot).on_battlefield() {
        return could(s);
    }
    let entry = Entry {
        controller: Some(player),
        ..Entry::default()
    };
    layers::entered(s, t, slot, entry, None, could).unwrap_or(true)
}

/// Whether the object in `slot` has an ability on the face `entry` turns up that lets it enter as
/// a copy of another object.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with before a copy is chosen (see CR 614.12)"
)]
pub(crate) fn may_enter_as_copy<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
) -> bool {
    t.can(Capability::ChoosesAsEnters)
        && entering_values(s, t, slot, entry, None)
            .face(t)
            .abilities
            .iter()
            .any(|ability| {
                ability
                    .replacement()
                    .is_some_and(|r| r.rewrite.enters_as_copy())
            })
}

/// Whether the face of `slot` that `entry` turns up is printed as an Aura, Equipment, or
/// Fortification (before any copy choice is applied).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with before a copy is chosen (see CR 614.12)"
)]
pub(crate) fn printed_attaches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
) -> bool {
    let subtypes = entering_values(s, t, slot, entry, None)
        .face(t)
        .subtypes
        .read(&Words::NONE);
    subtypes.contains(Subtype::Aura)
        || subtypes.contains(Subtype::Equipment)
        || subtypes.contains(Subtype::Fortification)
}

/// What an object put onto the battlefield attached to something is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Attaches {
    Aura,
    Equipment,
    /// Neither, so it is attached to nothing.
    Neither,
}

/// What the object in `slot` is, entering the battlefield as `entry` says, and whether it may be
/// attached to `host`, the one player or permanent the effect that puts it there names
/// ([`may_enter_attached`]). It may be attached to nothing if the effect names none.
#[cold]
#[inline(never)]
pub(crate) fn may_enter_attached_to<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    slot: L::Slot,
    entry: Entry<L>,
    host: Option<Attachment<L::Slot>>,
) -> Result<(Attaches, bool), Full> {
    let among = match host {
        Some(Attachment::Object(host)) => Bitboard::single(host),
        Some(Attachment::Player(_)) | None => Bitboard::EMPTY,
    };
    let (attaches, hosts) = may_enter_attached(s, t, sink, slot, entry, among)?;
    if let (Attaches::Aura, Some(Attachment::Player(player))) = (attaches, host) {
        let copied = selected_copy(sink, slot);
        let allowed = layers::entered(s, t, slot, entry, copied, |copy| {
            attach::may_enchant_player(copy, t, slot, player)
        })?;
        return Ok((attaches, allowed));
    }
    Ok((attaches, !hosts.is_empty()))
}

/// What the object in `slot` is, entering the battlefield as `entry` says, and which of the
/// permanents `among` it may be attached to, asked of it as it would exist on the battlefield
/// ([`layers::entered`]): those its enchant abilities allow for an Aura, and those it may equip
/// for an Equipment, or fortify for a Fortification. Protection forbids them all (see CR 702.16c).
///
/// [`Full`] if the copy ran out of room.
#[cold]
#[inline(never)]
pub(crate) fn may_enter_attached<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    slot: L::Slot,
    entry: Entry<L>,
    among: Bitboard<L::Slot>,
) -> Result<(Attaches, Bitboard<L::Slot>), Full> {
    may_enter_attached_as(s, t, slot, entry, selected_copy(sink, slot), among)
}

/// [`may_enter_attached`] for an object that enters as a copy of `copied`, if it is one.
#[cold]
#[inline(never)]
pub(super) fn may_enter_attached_as<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
    among: Bitboard<L::Slot>,
) -> Result<(Attaches, Bitboard<L::Slot>), Full> {
    layers::entered(s, t, slot, entry, copied, |copy| {
        let is = |subtype| t.subtypes().has(subtype).of(copy.derived(slot).subtypes);
        if is(Subtype::Aura) {
            let hosts = among.filter(|host| attach::may_enchant(copy, t, slot, host));
            (Attaches::Aura, hosts)
        } else if is(Subtype::Equipment) || is(Subtype::Fortification) {
            let hosts = among.filter(|host| attach::may_equip_in(copy, t, slot, host));
            (Attaches::Equipment, hosts)
        } else {
            (Attaches::Neither, Bitboard::EMPTY)
        }
    })
}
