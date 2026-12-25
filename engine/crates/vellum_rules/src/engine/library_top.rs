//! Looking at something any time: before a decision is built, each player a rule change lets
//! look at their library's top card or at their opponents' face-down creatures learns them,
//! and each player playing with their top card revealed reveals it to every player.
//!
//! Implements: none. Keeps what players know (see CR 401.5 and see CR 708.5).

use crate::bitboard::Bitboard;
use crate::card::Types;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Pending, RuleKind, State};
use crate::table::{Capability, GameTable};
use vellum_card::{Governed, PlayerRules};
use vellum_kernel::listener::is_look_at_top;

/// Has each player look at what a rule change lets them look at any time. Out of line: only a
/// game whose table has such a rule change comes here.
#[cold]
#[inline(never)]
pub(super) fn look_any_time<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) {
    if t.looks_at_library_top() {
        look_at_tops(s, t, sink);
    }
    if t.looks_at_face_down() && s.any_face_down() {
        look_at_face_down(s, t, sink);
    }
}

/// Has each player under [`PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN`] look at the face-down
/// creatures their opponents control (see [CR 708.5]), which no player otherwise may. What a
/// player has seen they know until the permanent leaves the battlefield, whatever becomes of
/// the permission.
///
/// [CR 708.5]: https://yawgatog.com/resources/magic-rules/#R7085
fn look_at_face_down<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) {
    let looking = t.rules_of(RuleKind::Player);
    for player in s.players().in_seat_order() {
        let looks = s.rules_for(player).common(looking).iter().any(|id| {
            matches!(t.rule(id).what, Governed::Player(changes)
                if changes.contains(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN))
        });
        if !looks {
            continue;
        }
        let opponents = s.opponents_of(player);
        let unseen: Bitboard<L::Slot> = (s.battlefield().iter().copied())
            .filter(|&slot| {
                s.object(slot).face().is_face_down()
                    && !s.knows(player, slot)
                    && opponents.contains(s.controller(slot))
                    && s.types(t, slot).contains(Types::CREATURE)
            })
            .collect();
        if !unseen.is_empty() {
            s.look(sink, player, unseen);
        }
    }
}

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
/// player has finished taking that special action."
///
/// [CR 401.5]: https://yawgatog.com/resources/magic-rules/#R4015
fn look_at_tops<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) {
    if matches!(
        s.pending(),
        Pending::Casting(_)
            | Pending::EnterPayingLife { .. }
            | Pending::EnterPaying { .. }
            | Pending::EnterCopying { .. }
            | Pending::EnterChoosing { .. }
    ) {
        return;
    }
    let looking = t.rules_of(RuleKind::Player);
    let granted = t.can(Capability::GrantsLibraryLook);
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
        } else if !s.knows(player, top) && (looks || (granted && granted_look(s, t, player))) {
            s.look(sink, player, Bitboard::single(top));
        }
    }
}

/// Whether a permanent `player` controls has been granted "You may look at the top card of your
/// library any time.", as an equipped creature may be (see [CR 109.5]): "The words
/// “you” and “your” on an object refer to the object’s controller", whoever controls what grants
/// it. A permanent that lost its abilities after it was granted this one lets nobody look, but a
/// card already seen stays known.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
fn granted_look<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    (s.battlefield().iter().copied())
        .filter(|&slot| s.controller(slot) == player)
        .flat_map(|slot| s.granted_abilities(t, slot))
        .find(|&(_, ability)| is_look_at_top(ability))
        .inspect(|&(_, ability)| crate::coverage::hit(ability))
        .is_some()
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
