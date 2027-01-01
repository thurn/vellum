//! Which cards a permission to cast some of the cards exiled with a permanent allows now
//! ([`vellum_card::Governed::LinkedCast`]): "During your turn, you may cast creature spells from
//! among cards you own exiled with this creature by removing three counters from among creatures you
//! control in addition to paying their other costs."
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).

use vellum_card::{AddedGrant, Governed, LinkedCast};
use vellum_kernel::memos::LinkKind;

use super::{castable_faces, permission};
use crate::bitboard::Bitboard;
use crate::card::Face;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleId, RuleKind, State, Zone};
use crate::table::{Capability, GameTable};

/// The cards in exile that the rule change `id` of the permanent in `maker`, whose terms are
/// `linked`, lets `player`, its controller, cast as `face`, or as any of their faces if none is
/// given. None once the player has used a permission for one spell each turn.
///
/// The cards are those that this permanent exiled ([`LinkKind::ExiledWith`]), so one that left and
/// returned has none. The most a spell's mana value may be is counted now, as the player begins to
/// cast it. A spell is compared by the mana value of the face it is cast as, with an X of 0, since
/// only a spell cast for nothing has such a limit (see CR 107.3b).
pub(super) fn cards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (maker, id): (L::Slot, RuleId),
    player: Seat,
    linked: &LinkedCast,
    face: Option<&Face>,
) -> Option<Bitboard<L::Slot>> {
    if linked.once && rule_change::unused_by(s, t, maker, id, player).is_none() {
        return None;
    }
    let most = linked.max.map(|&max| {
        // An amount too large to count limits nothing.
        crate::interpret::amount_for(s, t, maker, player, max).unwrap_or(u32::MAX)
    });
    let allows = |slot: L::Slot, face: &Face| {
        rule_change::accepts_cast(s, t, player, slot, linked.filter, face, 0)
            && most.is_none_or(|most| u32::from(face.cost.mana_value()) <= most)
    };
    let exiled = s.linked(LinkKind::ExiledWith, s.object_ref(maker));
    Some(exiled.filter(|slot| {
        (!linked.own_only || s.object(slot).owner() == Some(player))
            && (!linked.this_turn
                || (s.players().in_seat_order()).any(|by| s.exiled_this_turn_by(slot, by)))
            && face.map_or_else(
                || castable_faces(s, t, slot).any(|face| allows(slot, face)),
                |face| allows(slot, face),
            )
    }))
}

/// The cards in exile that `player` may cast now for what `grant` asks beside their other costs,
/// under a permanent's permission ([`vellum_card::AddedBy::LinkedExile`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn paying<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    grant: AddedGrant,
) -> Bitboard<L::Slot> {
    rule_change::makers(s, t, RuleKind::CastExiledWithThis)
        .filter(|&(_, id, you)| you == player && t.rule(id).what.added_grant() == Some(grant))
        .filter_map(|(maker, id, _)| {
            let Governed::LinkedCast(linked) = t.rule(id).what else {
                return None;
            };
            cards(s, t, (maker, id), player, linked, None)
        })
        .fold(Bitboard::EMPTY, |all, cards| all | cards)
}

/// The cards in exile that `player` may cast now for some cost beside their other costs, under a
/// permanent's permission ([`paying`]).
pub(super) fn paying_any<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    (t.keyed_grants().added())
        .filter(|(_, grant, _)| grant.by == vellum_card::AddedBy::LinkedExile)
        .fold(Bitboard::EMPTY, |all, (_, grant, _)| {
            all | paying(s, t, player, grant)
        })
}

/// Whether a permanent lets `player` cast the card in `slot`, in exile, for some cost beside its other
/// costs ([`paying`]). One test in a game where no permission asks for one.
#[inline]
pub(in crate::casting) fn asks_beside<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    t.keyed_grants().added().next().is_some()
        && s.object(slot).zone() == Zone::Exile
        && paying_any(s, t, player).contains(slot)
}

/// Whether some permanent or the card itself lets `player` cast the card in `slot`, in exile, for
/// its own costs, for nothing, or for another cost beside them.
pub(in crate::casting) fn offers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    permission(s, t, player, slot).is_some()
        || t.can(Capability::CastsExiled) && asks_beside(s, t, player, slot)
}
