//! Uses up a resolved one-play permission to play a card exiled with a permanent
//! ([`vellum_card::Governed::PlayOneExiledWithThis`]), or to cast one spell from among them
//! ([`vellum_card::Governed::CastOneExiledWithThis`]).
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).

use vellum_kernel::memos::LinkKind;

use crate::card::FaceIx;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State, Zone};
use crate::table::{Capability, GameTable};

use super::{any_number, lands_after_spell, permitted, printed};

/// Handles exile-cast cleanup and [`once_per_type`] consumption when a spell commits, and ends what
/// lasts until a player casts a spell like it ([`crate::continuous::ended_by_cast`]).
#[inline]
pub(in crate::casting) fn commit_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut crate::replacement::event::Sink<L>,
    player: Seat,
    from: Zone,
) -> Result<(), Full> {
    super::end_until_cast(s, t, sink, from)?;
    crate::stack::trigger::forget_departed_permitters(s, t);
    crate::continuous::ended_by_cast(s, t, sink)?;
    if from == Zone::Exile {
        super::once_per_type::commit(s, t, player);
    }
    Ok(())
}

/// Consumes any standing exile permission at cast start, or returns the [`once_per_type`] group
/// to settle on the spell and consume on commitment. `maker` becomes the permanent whose permission
/// was used, where an ability linked to it may trigger ([`crate::stack::trigger::played_this_way`]).
#[inline]
pub(in crate::casting) fn begin_from_exile<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (player, slot, face): (Seat, L::Slot, FaceIx),
    (from, free_cost, from_priority, standing): (Zone, bool, bool, bool),
    maker: &mut Option<L::Slot>,
) -> Result<
    Option<(
        crate::state::RuleId,
        crate::state::ObjectRef<L>,
        vellum_card::Types,
    )>,
    Full,
> {
    let free_from_exile =
        from == Zone::Exile && free_cost && from_priority && t.can(Capability::CastsExiled);
    if free_from_exile && crate::casting::legal::free::relies_on_exiler(s, t, player, slot, face) {
        if let Some(info) = super::once_per_type::source_for(s, t, player, slot, face) {
            return Ok(Some(info));
        }
        super::use_once(s, t, player, slot)?;
    } else if standing {
        *maker = (*maker).or(use_limited_spell(s, t, player, slot, face)?);
    }
    Ok(None)
}

/// Uses up any standing per-turn or one-play exile permission relied on to cast `slot` as `face`.
/// The permanent that gave it, for one on each player's own turn.
#[inline]
fn use_limited_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Result<Option<L::Slot>, Full> {
    let maker = super::foreign::use_spell(s, t, player, slot, face)?;
    if maker.is_none()
        && !super::use_one_spell(s, t, player, slot, face)?
        && !use_one_play(s, t, player, slot, Some(face))
    {
        super::use_once_each_turn(s, t, player, slot, Some(face))?;
    }
    Ok(maker)
}

/// Ends one resolved one-play permission under which `player` plays the card in `slot`, still in
/// exile, as `face` (or as a land if `None`), unless an unlimited permission also allows it.
/// Says whether one was used up. One test in a game with no such permission.
#[inline]
fn use_one_play<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: Option<FaceIx>,
) -> bool {
    if !t.can(Capability::CastsExiled) || s.object(slot).zone() != Zone::Exile {
        return false;
    }
    consume_one_play(s, t, player, slot, face)
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn consume_one_play<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: Option<FaceIx>,
) -> bool {
    let face = face.map(|face| s.copiable(slot).turned(t, face).face(t));
    let used = s
        .started_group_rules(player, t.rules_of(RuleKind::CastExiledWithThis))
        .find_map(|(id, _, source)| {
            let source = source?;
            let terms = (t.rule(id).what.exiled_casts()).filter(|terms| terms.one_play)?;
            // A permission for some spells plays no land, and is kept by a spell it refuses.
            let allows = terms.spells.is_none_or(|spells| {
                face.is_some_and(|face| {
                    crate::continuous::rule_change::accepts_cast(
                        s, t, player, slot, spells, face, 0,
                    )
                })
            });
            (allows && s.linked(LinkKind::ExiledWith, source).contains(slot))
                .then_some((id, source))
        });
    let Some((id, source)) = used else {
        return false;
    };
    let freely = if let Some(face) = face {
        printed(s, t, player, slot, Some(face))
            || any_number(s, t, player, Some(face)).any(|(cards, terms)| {
                cards.contains(slot)
                    && !terms.one_play
                    && !terms.once_on_your_turn
                    && !terms.one_spell_each_turn
                    && !terms.pay_life
                    && !terms.free
            })
    } else {
        crate::casting::land::permitted_lands(s, t, player).contains(slot)
            || lands_after_spell(s, t, player).contains(slot)
            || permitted(s, t, player, None).any(|(cards, terms)| {
                cards.contains(slot) && terms.lands && !terms.once_on_your_turn && !terms.one_play
            })
    };
    if freely {
        return false;
    }
    s.end_one_rule_with(player, id, source)
}

/// [`use_once`] for the land card in `slot` that `player` plays from exile, unless a permission that
/// lets them play any number of cards allows it. One for a single card on each player's own turn
/// ([`vellum_card::Governed::LinkedPlayOnOwnTurn`]) has its linked ability trigger.
#[cold]
#[inline(never)]
pub(in crate::casting) fn use_for_land<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    let freely = crate::casting::land::permitted_lands(s, t, player).contains(slot)
        || lands_after_spell(s, t, player).contains(slot)
        || permitted(s, t, player, None).any(|(cards, terms)| {
            cards.contains(slot)
                && terms.lands
                && !terms.once_on_your_turn
                && !terms.one_play
                && !terms.one_play_on_own_turn
        });
    if freely {
        return Ok(());
    }
    if let Some(maker) = super::foreign::use_land(s, t, player, slot)? {
        let land = s.object_ref(slot);
        return crate::stack::trigger::played_this_way(s, t, player, maker, land);
    }
    if use_one_play(s, t, player, slot, None) {
        return Ok(());
    }
    super::use_once(s, t, player, slot)
}
