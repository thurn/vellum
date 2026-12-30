//! Looking at something any time: before a decision is built, each player a rule change lets
//! look at their library's top card or at their opponents' face-down creatures learns them,
//! and each player playing with their top card or their hand revealed shows it to every player.
//! The cards a permanent lets its controller play from outside the game are found here too.
//!
//! Implements: none. Keeps what players know (see CR 401.5, see CR 701.20a and see CR 708.5).

use crate::bitboard::Bitboard;
use crate::card::Types;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{Pending, RuleKind, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_card::{Governed, PlayerRules};
use vellum_kernel::memos::LinkKind;

/// Has each player look at what a rule change lets them look at any time. Out of line: only a
/// game whose table has such a rule change comes here.
///
/// Returns whether the layer results are stale after it. A static ability may ask what the card
/// just revealed is ("as long as the top card of your library is black"), so the caller applies
/// the layers and checks the state-based actions before it calls this again for the rest.
#[cold]
#[inline(never)]
pub(super) fn look_any_time<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    if t.can(Capability::FollowsTopCard) {
        s.end_off_top();
    }
    if t.looks_at_library_top() {
        look_at_tops(s, t, sink);
        if s.is_derived_stale() {
            return Ok(true);
        }
    }
    if t.looks_at_face_down() && s.any_face_down() {
        look_at_face_down(s, t, sink);
    }
    if t.looks_at_exiled_with_this() {
        look_at_exiled_with_this(s, t, sink)?;
    }
    if t.reveals_hands() {
        reveal_hands(s, t, sink);
    }
    if t.can(Capability::OffersEachTurn) {
        crate::casting::offer_outside(s, t)?;
    }
    Ok(s.is_derived_stale())
}

/// Has the controller of each permanent with [`Governed::LookAtExiledWithThis`] look at the
/// face-down cards in exile linked to it (see [CR 406.3] and see [CR 607.2a]). The permission is
/// recorded in [`State::allow_exile_look`] so a player who was once allowed to look keeps it
/// while the card stays exiled, even if another player later gains control of the permanent.
///
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
fn look_at_exiled_with_this<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let mut grants: Vec<(Seat, Bitboard<L::Slot>)> = Vec::new();
    for (maker, _, you) in
        crate::continuous::rule_change::makers(s, t, RuleKind::LookAtExiledWithThis)
    {
        let exiled = s.linked(LinkKind::ExiledWith, s.object_ref(maker)) & s.in_zone(Zone::Exile);
        if exiled.is_empty() {
            continue;
        }
        let unseen = exiled.filter(|slot| {
            s.object(slot).face().is_face_down()
                && (!s.knows(you, slot) || !s.may_look_in_exile(you, slot))
        });
        if !unseen.is_empty() {
            grants.push((you, unseen));
        }
    }
    for (player, cards) in grants {
        s.allow_exile_look(cards, vellum_kernel::PlayerSet::only(player))?;
        let unknown = cards.filter(|slot| !s.knows(player, slot));
        if !unknown.is_empty() {
            s.look(sink, player, unknown);
        }
    }
    Ok(())
}

/// Shows every player the hand of each player under [`PlayerRules::HAND_REVEALED`]
/// (see [CR 701.20a]): "To reveal a card, show that card to all players for a brief time. If an effect
/// causes a card to be revealed, it remains revealed for as long as necessary to complete the parts
/// of the effect that card is relevant to." A card seen this way stays known once the rule has
/// ended, for as long as it stays in the hand, and one drawn later is not. No event tells of it,
/// since nothing happens to the cards: each is seen where it lies.
///
/// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
#[cold]
#[inline(never)]
fn reveal_hands<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) {
    let changing = t.rules_of(RuleKind::Player);
    for player in s.players().in_seat_order() {
        let reveals = s.rules_for(player).common(changing).iter().any(|id| {
            matches!(t.rule(id).what, Governed::Player(changes)
                if changes.contains(PlayerRules::HAND_REVEALED))
        });
        if !reveals {
            continue;
        }
        for &slot in s.hand_by_definition(player).iter() {
            if !s.players().in_seat_order().all(|p| s.knows(p, slot)) {
                s.show_to_all(sink, slot);
            }
        }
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
    if s.being_cast().is_some()
        || matches!(
            s.pending(),
            Pending::EnterPayingLife { .. }
                | Pending::EnterPaying { .. }
                | Pending::EnterCopying { .. }
                | Pending::EnterChoosing { .. }
        )
    {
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
        if !t.rules_of(RuleKind::PlayOpponentLibraryTop).is_empty() {
            look_at_theirs(s, t, sink, player);
        }
        let Some(top) = s.library_cards_from_top(player).next() else {
            continue;
        };
        if reveals {
            if !s.players().in_seat_order().all(|p| s.knows(p, top)) {
                s.reveal(sink, player, top);
                // A static ability may ask what the card is, so the rules of the players after
                // this one are read only once the layers have applied again.
                if s.is_derived_stale() {
                    return;
                }
            }
        } else if !s.knows(player, top) && looks {
            s.look(sink, player, Bitboard::single(top));
        }
    }
}

/// Has `player` look at the top card of each opponent's library that an effect lets them look at any
/// time ([`Governed::PlayOpponentLibraryTop`]). Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
fn look_at_theirs<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>, player: Seat) {
    let unseen: Bitboard<L::Slot> = crate::casting::opponents_whose_library_plays(s, t, player)
        .filter_map(|(opponent, _)| s.library_cards_from_top(opponent).next())
        .filter(|&top| !s.knows(player, top))
        .collect();
    if !unseen.is_empty() {
        s.look(sink, player, unseen);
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
    // The card drawn just before may be the one that a rule change of this kind follows.
    if t.can(Capability::FollowsTopCard) {
        s.end_off_top();
    }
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
