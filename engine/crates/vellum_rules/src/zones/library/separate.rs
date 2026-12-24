//! Cards looked at and separated into a face-down pile and a face-up pile, one of which
//! another player chooses ([`vellum_card::Taken::FaceDownPile`]).
//!
//! Implements: CR 700.3, CR 700.3a, CR 700.3d

use vellum_card::Players;

use super::revealed;
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop};
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::Zone;
use crate::zones;

/// "Look at the top [look] cards of your library and separate them into a face-down pile and a
/// face-up pile. An opponent chooses one of those piles. Put that pile into your hand and the
/// other into your graveyard."
///
/// The player picks the cards of the face-down pile, and the rest are the face-up pile
/// ([CR 700.3a]): "Each of the affected objects must be put into exactly one of those piles,
/// unless the effect specifies otherwise." Either pile may be empty ([CR 700.3d]): "A pile can
/// contain zero or more objects." The cards stay in the library until a pile is chosen (see
/// CR 700.3c).
///
/// The other players learn only the face-up cards. Each pick is hidden
/// ([`choices::hidden_pick`]), so a state dealt anew for one of them puts the same slots in the
/// face-down pile whatever cards it deals there. The choice of a pile is asked even when one is
/// empty. With no card looked at, nothing is asked. The outcome is the cards of the pile that
/// was chosen.
///
/// [CR 700.3a]: https://yawgatog.com/resources/magic-rules/#R7003a
/// [CR 700.3d]: https://yawgatog.com/resources/magic-rules/#R7003d
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    chooser: Players,
) -> Result<Outcome<L>, Stop> {
    let mut taken = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let looked = super::top(run.state(), player, look);
        if looked.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        zones::look_at(game, player, looked);
        let count = |cards: Bitboard<L::Slot>| u16::try_from(cards.count()).unwrap_or(u16::MAX);
        let prompt = Prompt::new(Purpose::Separate)
            .part(Part::First)
            .count(count(looked));
        let mut down = Bitboard::EMPTY;
        while !(looked & !down).is_empty() {
            let left = looked & !down;
            let prompt = prompt.most(count(left));
            let Some(slot) = choices::hidden_pick(game, resolution, player, left, prompt)? else {
                break;
            };
            down.insert(slot);
        }
        let up = looked & !down;
        revealed::reveal_dig(game, player, up)?;
        let Some(chooser) = choices::choose_a_player(run, player, chooser)? else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let (chosen, other) =
            if choices::choose_pile(game, resolution, chooser, down, count(looked))? {
                (down, up)
            } else {
                (up, down)
            };
        zones::move_all_by(game, player, chosen, Zone::Hand, Reason::Effect)?;
        revealed::rest_to_graveyard(game, player, other)?;
        taken |= chosen;
    }
    Ok(Outcome::acted_on(run.state(), taken))
}
