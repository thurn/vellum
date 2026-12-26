//! The exile of cards looked at face down, as hideaway's.
//!
//! Implements: none. Uses the zone mutators and the links between objects.

use vellum_card::prompt;

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::resolution::Resolution;
use crate::state::Zone;
use crate::zones;
use vellum_kernel::memos::LinkKind;

/// [`vellum_card::Taken::FaceDown`]: `player` chooses `n` of the cards `looked` at, or all of them if there
/// are fewer (see CR 609.3), and exiles them face down together, linked to the source of what
/// is resolving, as hideaway says
/// (see [CR 702.75a](https://yawgatog.com/resources/magic-rules/#R70275a)): "Exile one of them
/// face down and put the rest on the bottom of your library in a random order." The player
/// looked at the cards, so they still know them in exile (see CR 406.3). No other player who
/// did not know a card already learns it, its owner included. With no cards looked at, nothing
/// is exiled. Returns the cards exiled. A source that has left the battlefield since is a new
/// object, so the cards are linked to nothing (see CR 607.2a). Out of line: only a game with
/// such an exile comes here.
#[cold]
#[inline(never)]
pub(super) fn hide<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    looked: Bitboard<L::Slot>,
    n: u8,
    rest_place: prompt::Place,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut left = looked;
    for more in (1..=n).rev() {
        if left.is_empty() {
            break;
        }
        let pick = Prompt::new(Purpose::Look)
            .count(u16::try_from(left.count()).unwrap_or(u16::MAX))
            .most(more.into())
            .places(prompt::Place::Exile, rest_place);
        left.remove(choices::pick(game, resolution, player, left, pick)?);
    }
    let cards = looked & !left;
    if cards.is_empty() {
        return Ok(cards);
    }
    zones::exile_face_down_by(game, player, cards, Reason::Effect)?;
    game.state
        .allow_exile_look(cards, vellum_kernel::PlayerSet::only(player))?;
    let exiled = cards & game.state.in_zone(Zone::Exile);
    if let Some(source) = resolution.source() {
        crate::objects::linked::link(game, exiled, source, LinkKind::ExiledWith)?;
    }
    Ok(exiled)
}
