//! Playing the top card of an opponent's library, as "you may look at the top card of their library
//! any time, you may play the top card of their library" lets a player do until end of turn
//! ([`Governed::PlayOpponentLibraryTop`]). A resolved effect says so, and its entry keeps the seat
//! of the opponent it chose, one more than its number.
//!
//! Implements: none. Reads a rule change that permits a cast or a land play (see CR 601.3).

use vellum_card::{Governed, OneAtATime, Types};

use crate::bitboard::Bitboard;
use crate::casting::land::face::land_face;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleId, RuleKind, State, Zone};
use crate::table::GameTable;

use super::super::costs::From;
use super::copies;

/// The opponents whose library's top card `player` may look at and play now, each once for every
/// effect that says so, with whether mana may be spent on a spell cast from there as though it were
/// mana of any color. Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
pub(crate) fn opponents<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (Seat, bool)> {
    OneAtATime(
        chosen(s, t, player, RuleKind::PlayOpponentLibraryTop).filter_map(move |(id, opponent)| {
            let Governed::PlayOpponentLibraryTop { any_color, .. } = t.rule(id).what else {
                return None;
            };
            Some((opponent, any_color))
        }),
    )
}

/// The rule changes of `kind` that resolved effects started for `player`, each with the opponent
/// whose cards it is about, who is still in the game.
pub(super) fn chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kind: RuleKind,
) -> impl Iterator<Item = (RuleId, Seat)> {
    s.started_rules_each(player, t.rules_of(kind))
        .filter_map(move |(id, number)| {
            let seat = number.checked_sub(1)?;
            let opponent = (s.players().in_seat_order()).find(|p| u32::from(p.get()) == seat)?;
            Some((id, opponent))
        })
}

/// Whether the card in `slot` has a face that can be cast as a spell.
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub(super) fn is_spell<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    copies::castable_def(s, t, slot, From::Priority).is_some_and(|def| {
        def.face_ixs().any(|ix| {
            let face = def.face(ix);
            face.playable() && !face.types.intersects(Types::LAND)
        })
    })
}

/// Whether `player` may play the card in `slot` because it is on top of an opponent's library, and
/// if so whether mana may be spent on it as though it were mana of any color. One test in a game
/// with no such card.
#[inline]
pub(in crate::casting) fn permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<bool> {
    if t.rules_of(RuleKind::PlayOpponentLibraryTop).is_empty()
        || s.object(slot).zone() != Zone::Library
    {
        return None;
    }
    opponents(s, t, player)
        .filter(|&(opponent, _)| s.library_cards_from_top(opponent).next() == Some(slot))
        .map(|(_, any_color)| any_color)
        .reduce(|a, b| a || b)
}

/// The top cards of the opponents' libraries that `player` may play now.
fn tops<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    opponents(s, t, player)
        .filter_map(|(opponent, _)| s.library_cards_from_top(opponent).next())
        .collect()
}

/// Those of the top cards `player` may play that can be cast as a spell.
#[cold]
#[inline(never)]
pub(super) fn spells<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    tops(s, t, player).filter(|slot| is_spell(s, t, slot))
}

/// Those of the top cards `player` may play that are lands, whatever land plays they have left
/// (see [CR 305.1]). Nothing in a game with no such card.
///
/// [CR 305.1]: https://yawgatog.com/resources/magic-rules/#R3051
#[inline]
pub(crate) fn lands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    if t.rules_of(RuleKind::PlayOpponentLibraryTop).is_empty() {
        return Bitboard::EMPTY;
    }
    tops(s, t, player).filter(|slot| {
        land_face(s, t, slot).is_some()
            && !rule_change::prohibits_land_from_zone(s, t, slot, Zone::Library, player)
    })
}
