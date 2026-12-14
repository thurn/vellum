//! Looking at or revealing the top card of a library any time: before a decision is built,
//! each player a rule change lets look at their library's top card learns it, and each player
//! playing with their top card revealed reveals it to every player.
//!
//! Implements: none. Keeps players' knowledge of a library's top card (see CR 401.5).

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Pending, RuleKind, State};
use crate::table::GameTable;
use vellum_card::{Governed, PlayerRules};

/// Has each player under a rule change that lets them look at the top card of their library
/// any time ([`PlayerRules::LOOK_AT_TOP_OF_LIBRARY`]) look at it, or reveals it to every
/// player when they play with it revealed ([`PlayerRules::TOP_CARD_REVEALED`]), if it is not
/// yet known to everyone who should see it. Settling the card's identity keeps a search's
/// determinization from moving a known top card. Knowledge lasts until the card moves to a
/// hidden zone or is shuffled.
///
/// Not while a spell is being cast or an ability activated, or while a land being played is
/// still entering (see [CR 401.5]): "If the top card of the player's library changes while a
/// spell is being cast, the new top card won't be revealed and can't be looked at until the
/// spell becomes cast ... If the top card of the player's library changes while a player is
/// taking a special action ... the new card won't be revealed and can't be looked at until the
/// player has finished taking that special action." Out of line: only a game whose table has
/// such a rule change comes here.
///
/// [CR 401.5]: https://yawgatog.com/resources/magic-rules/#R4015
#[cold]
#[inline(never)]
pub(super) fn look_at_tops<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) {
    if matches!(
        s.pending(),
        Pending::Casting(_)
            | Pending::EnterPayingLife { .. }
            | Pending::EnterPaying { .. }
            | Pending::EnterChoosing { .. }
    ) {
        return;
    }
    let looking = t.rules_of(RuleKind::Player);
    for player in s.players().in_seat_order() {
        let mut reveals = false;
        let mut looks = false;
        for id in s.rules_for(player).common(looking).iter() {
            if let Governed::Player(changes) = t.rule(id).what {
                reveals |= changes.contains(PlayerRules::TOP_CARD_REVEALED);
                looks |= changes.contains(PlayerRules::LOOK_AT_TOP_OF_LIBRARY);
            }
        }
        let Some(top) = s.library_cards_from_top(player).next() else {
            continue;
        };
        if reveals {
            if !s.players().in_seat_order().all(|p| s.knows(p, top)) {
                s.reveal(sink, player, top);
            }
        } else if looks && !s.knows(player, top) {
            s.look(sink, player, Bitboard::single(top));
        }
    }
}

/// Reveals the top card of `player`'s library to every player if `player` is under
/// [`PlayerRules::TOP_CARD_REVEALED`] and not every player knows it yet. Called before each
/// individual draw (see [CR 121.2]: "If a player is instructed to draw multiple cards, that
/// player performs that many individual card draws.") so each card drawn in a multi-card draw
/// is revealed as it becomes the top card (see [CR 401.5]). Out of line: only a game whose
/// table has a library-top rule comes here.
///
/// [CR 121.2]: https://yawgatog.com/resources/magic-rules/#R1212
/// [CR 401.5]: https://yawgatog.com/resources/magic-rules/#R4015
#[cold]
#[inline(never)]
pub(crate) fn reveal_top<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) {
    let looking = t.rules_of(RuleKind::Player);
    let reveals = s.rules_for(player).common(looking).iter().any(|id| {
        matches!(t.rule(id).what, Governed::Player(changes)
            if changes.contains(PlayerRules::TOP_CARD_REVEALED))
    });
    if !reveals {
        return;
    }
    let top = s.library_cards_from_top(player).next();
    if let Some(top) = top
        && !s.players().in_seat_order().all(|p| s.knows(p, top))
    {
        s.reveal(sink, player, top);
    }
}
