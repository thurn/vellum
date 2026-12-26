//! Cloaking a shuffled pile of permanents: "Exile any number of face-up creatures you control
//! with disguise in a face-down pile, shuffle that pile, then cloak them."
//!
//! Implements: none. The shuffle module declares shuffling a pile (see CR 701.24).
//!
//! The pile leaves the battlefield with the replacements and triggers of any exile, the kernel
//! deals its cards anew among the places they are kept in ([`State::rebind_at_random`]), and they
//! are cloaked as any other card is ([`super::manifest`]).
//!
//! [`State::rebind_at_random`]: crate::state::State::rebind_at_random

use vellum_card::{FaceDownWay, Objects};

use super::manifest;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Reason;
use crate::state::{State, Zone};
use crate::table::GameTable;
use crate::zones;

/// [`vellum_card::KeywordEffect::CloakShuffled`]: exiles the permanents `objects` names in a
/// face-down pile, shuffles the pile and cloaks its cards for the ability's controller, all at
/// once. A token is exiled and stays there until it ceases to exist (see [CR 111.8]): "A token
/// that has left the battlefield can't move to another zone or come back onto the battlefield."
/// So does a card that a replacement effect put elsewhere. With `tapped` the permanents enter
/// tapped ([`vellum_card::KeywordEffect::CloakShuffledTapped`]). The outcome is the permanents
/// cloaked.
///
/// [CR 111.8]: https://yawgatog.com/resources/magic-rules/#R1118
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    tapped: bool,
) -> Result<Outcome<L>, Stop> {
    let named = run.elsewhere_than(objects, Zone::Exile);
    if named.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(named)?;
    let pile = run.with_piles(named);
    let (taker, player) = (run.taker(), run.you());
    let game = run.game();
    zones::exile_face_down_by(game, taker, named, Reason::Exile)?;
    let s = &*game.state;
    let cards = pile.filter(|slot| {
        let object = s.object(slot);
        object.zone() == Zone::Exile && !object.is_token()
    });
    shuffle(game.state, game.table, cards)?;
    let cards = manifest::allowed(game, cards, player, FaceDownWay::Cloak.face())?;
    manifest::manifest_together(game, cards, player, FaceDownWay::Cloak, tapped)?;
    Ok(run.now_in(cards, Zone::Battlefield))
}

/// Shuffles the pile `cards` in exile (see [CR 701.24a]): "To shuffle a library or a face-down pile of
/// cards, randomize the cards within it so that no player knows their order." A slot belongs to
/// the player whose deck its card is from, so the cards of each owner are dealt anew among
/// themselves. A commander keeps its slot, since what the game knows of a commander is kept by
/// slot, and every player still knows which card it is. So where a player owns only
/// one card of the pile, its slot still holds it, but no player is told so. A pile of one card has
/// no order to hide.
///
/// [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a
fn shuffle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if cards.count() < 2 {
        return Ok(());
    }
    let ordered = s.in_game_order(t, cards)?;
    for owner in s.players().in_seat_order() {
        let mut theirs: L::Queue<L::Slot, 64> = Default::default();
        for &slot in ordered.iter() {
            if s.object(slot).owner() == Some(owner) && !s.is_commander(slot) {
                theirs.push(slot)?;
            }
        }
        if !theirs.is_empty() {
            s.rebind_at_random(theirs.as_slice())?;
        }
    }
    Ok(())
}
