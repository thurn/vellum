//! Populate ([CR 701.36]).
//!
//! [CR 701.36]: https://yawgatog.com/resources/magic-rules/#R70136

use vellum_card::{Arrival, Players, Prompt, Purpose, Types};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::zones::tokens;

/// [`KeywordEffect::Populate`](vellum_card::KeywordEffect::Populate) ([CR 701.36a]): "To
/// populate means to choose a creature token you control and create a token that's a copy of
/// that creature token." A player who controls none creates nothing ([CR 701.36b]): "If you
/// control no creature tokens when instructed to populate, you won't create a token."
///
/// Each player does it in turn order. The token is chosen as the instruction resolves (see
/// CR 608.2d), so it is no target; the player is asked only between several. The copy takes the
/// copiable values of the chosen token (see CR 707.2), which are those of what it copies if it is
/// itself a copy, and a transformed double-faced token's copy enters with its back face up
/// (see CR 707.8a). The outcome is the tokens created.
///
/// [`KeywordEffect::PopulateArriving`](vellum_card::KeywordEffect::PopulateArriving) is the same
/// action with a token that enters as `arrival` says. One that enters attacking attacks what its
/// controller chooses (see CR 508.4) and was never declared as an attacker, so nothing triggers
/// on it attacking. A copy that is not a creature enters tapped but not attacking (see
/// CR 506.3a). [`Arrival::NONE`] is a plain populate.
///
/// [CR 701.36a]: https://yawgatog.com/resources/magic-rules/#R70136a
/// [CR 701.36b]: https://yawgatog.com/resources/magic-rules/#R70136b
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    arrival: Arrival,
) -> Result<Outcome<L>, Stop> {
    let mut created = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let candidates = creature_tokens(game, player);
        let slot = match candidates.one_per_stack().sole() {
            Some(slot) => slot,
            None if candidates.is_empty() => continue,
            None => {
                let prompt = Prompt::new(Purpose::Choose).most(1);
                choices::pick(game, resolution, player, candidates, prompt)?
            }
        };
        created |= tokens::create_copy_of(run, player, slot, arrival)?;
    }
    Ok(tokens::created(run, created)?)
}

/// The creature tokens `player` controls.
fn creature_tokens<L: Layout>(game: &Game<'_, L>, player: Seat) -> Bitboard<L::Slot> {
    let (s, t) = (game.state(), game.table());
    s.permanents().slots().filter(|slot| {
        s.object(slot).is_token_permanent()
            && s.controller(slot) == player
            && s.types(t, slot).contains(Types::CREATURE)
    })
}
