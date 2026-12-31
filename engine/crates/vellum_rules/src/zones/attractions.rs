//! Opening Attractions, the replacement that sends one to its owner's junkyard, and the visits a
//! roll makes (see [CR 718]).
//!
//! The kernel keeps which cards have an Astrotorium back and where each is
//! ([`vellum_kernel::attractions`]). Every function here is reached only in a game with an
//! Attraction deck, which is never dealt in [`crate::layout::Small`].
//!
//! Implements: CR 701.51, CR 701.52a, CR 718.6
//!
//! [CR 718]: https://yawgatog.com/resources/magic-rules/#R718

use vellum_card::{FaceIx, Players, Subtype};

use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{EventKind, MatchedEvent, Sink};
use crate::stack::trigger;
use crate::state::{ObjectRef, State, Zone};

/// Each of `players`, in turn order, opens `count` Attractions, one after another ([CR 701.51b]):
/// "To open an Attraction, move the top card of your Attraction deck off the Attraction deck, turn
/// it face up, and put it onto the battlefield under your control." A player whose deck is empty,
/// or who plays without one, opens nothing ([CR 701.51a]): "A player may open an Attraction only
/// during a game in which that player is playing with an Attraction deck". The outcome is those
/// that entered.
///
/// [CR 701.51a]: https://yawgatog.com/resources/magic-rules/#R70151a
/// [CR 701.51b]: https://yawgatog.com/resources/magic-rules/#R70151b
pub(crate) fn open_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: u8,
) -> Result<Outcome<L>, Full> {
    if !run.game().table.has_attractions() {
        return Ok(Outcome::NOTHING);
    }
    let mut opened = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        for _ in 0..count {
            opened |= open(run.game(), player)?;
        }
    }
    Ok(run.now_in(opened, Zone::Battlefield))
}

/// `player` opens the top card of their Attraction deck, if there is one, and it is returned if it
/// entered. An ability that triggers on it asks for no less ([CR 701.51c]): "If an effect prevents
/// that Attraction from entering the battlefield or replaces entering the battlefield with another
/// event, that ability doesn’t trigger."
///
/// [CR 701.51c]: https://yawgatog.com/resources/magic-rules/#R70151c
fn open<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<Bitboard<L::Slot>, Full> {
    let Some(&top) = game.state.attraction_deck(player).first() else {
        return Ok(Bitboard::EMPTY);
    };
    let card = game.state.object_ref(top);
    super::put_onto_battlefield(game, card, player, FaceIx::FRONT, None)?;
    if !game.state.object(top).on_battlefield() {
        return Ok(Bitboard::EMPTY);
    }
    let (s, t) = (&mut *game.state, game.table);
    if t.listens_anywhere().hears(EventKind::Acted) {
        let object = s.object_ref(top);
        trigger::match_built(s, t, &MatchedEvent::OpenedAttraction { object, player })?;
    }
    Ok(Bitboard::single(top))
}

/// The visits of `player`, who rolled `result` to visit their Attractions ([CR 701.52a]): "if you
/// control one or more Attractions with a number lit up that is equal to that result, each of those
/// Attractions has been “visited” and its visit ability triggers." The Attractions are all found
/// before any ability triggers. Returns them.
///
/// The caller makes the roll.
///
/// [CR 701.52a]: https://yawgatog.com/resources/magic-rules/#R70152a
pub fn visit<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    result: u8,
) -> Result<Vec<ObjectRef<L>>, Full> {
    let (s, t) = (&mut *game.state, game.table);
    layers::refresh(s, t, game.sink)?;
    let visited: Vec<ObjectRef<L>> = (s.battlefield().iter().copied())
        .filter(|&slot| s.controller(slot) == player)
        .filter(|&slot| s.has_subtype(t, slot, Subtype::Attraction))
        .filter(|&slot| s.attraction_lights(t, slot).has(result))
        .map(|slot| s.object_ref(slot))
        .collect();
    if t.listens_anywhere().hears(EventKind::Acted) {
        for &object in &visited {
            let event = MatchedEvent::Visited {
                object,
                player,
                result,
            };
            trigger::match_built(s, t, &event)?;
        }
    }
    Ok(visited)
}

/// Whether a card with an Astrotorium back may not go to `to` ([CR 718.6]): "If a card with an
/// Astrotorium card back would be put into a zone other than the battlefield, exile, or the command
/// zone from anywhere, instead its owner puts it into the command zone." A card that leaves the game
/// with its owner is put into no zone.
///
/// [CR 718.6]: https://yawgatog.com/resources/magic-rules/#R7186
fn turned_away(to: Zone) -> bool {
    matches!(
        to,
        Zone::Library | Zone::Hand | Zone::Graveyard | Zone::Stack
    )
}

/// Whether the move of the object in `slot` to `to` meets that replacement, for its own card or for
/// one under it. False without a test in a layout that keeps no command zone.
#[inline]
pub(crate) fn may_replace<L: Layout>(s: &State<L>, slot: L::Slot, to: Zone) -> bool {
    State::<L>::KEEPS_COMMAND_ZONE
        && s.has_attraction_cards()
        && (replaces(s, slot, to) || carries_one(s, slot, to))
}

/// Whether the replacement sends the object in `slot`, which is one card, to the command zone
/// instead of `to`. It competes there with the other replacements of the move (see CR 616.1).
#[inline]
pub(crate) fn replaces<L: Layout>(s: &State<L>, slot: L::Slot, to: Zone) -> bool {
    sends(s, slot, to) && !is_merged(s, slot)
}

/// Whether the card in `slot` goes to the command zone instead of `to`.
pub(crate) fn sends<L: Layout>(s: &State<L>, slot: L::Slot, to: Zone) -> bool {
    turned_away(to) && s.is_attraction_card(slot)
}

fn is_merged<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    s.has_piles() && s.pile(slot).next().is_some()
}

/// Whether the merged permanent in `slot`, which goes to `to`, has a card that goes to the command
/// zone instead. The permanent itself still goes to `to`, with the replacements and the triggers of
/// that move, since the rule is about the one card (see CR 718.6): a creature card that was merged
/// with an Attraction dies.
#[inline]
pub(crate) fn carries_one<L: Layout>(s: &State<L>, slot: L::Slot, to: Zone) -> bool {
    turned_away(to)
        && is_merged(s, slot)
        && std::iter::once(slot)
            .chain(s.pile(slot))
            .any(|card| s.is_attraction_card(card))
}

/// Notes that the cards of the merged permanent in `slot` go to `to` but for each with an
/// Astrotorium back, which goes on to the command zone ([`super::command::parts`]), unless a
/// commander's owner had them noted already.
pub(crate) fn part<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    to: Zone,
) -> Result<(), Full> {
    if carries_one(s, slot, to) && !sink.parted.iter().any(|&(leader, ..)| leader == slot) {
        sink.parted.push((slot, to, false))?;
    }
    Ok(())
}
