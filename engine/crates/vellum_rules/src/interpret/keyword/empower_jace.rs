//! Empower Jace ([CR 701.71]).
//!
//! [CR 701.71]: https://yawgatog.com/resources/magic-rules/#R70171

use vellum_card::{Amount, JACE_TOKEN, Players, Prompt, Purpose, Subtype, Types};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::CounterKind;
use crate::zones::counters::{self, Putter};
use crate::zones::tokens;

/// [`KeywordEffect::EmpowerJace`](vellum_card::KeywordEffect::EmpowerJace) ([CR 701.71a]): "To
/// empower Jace N means “If you don't control a Jace planeswalker token, create a blue Jace
/// planeswalker token with 0 loyalty, '[-1]: Surveil 1,' and '[-3]: Draw a card.' Choose a Jace
/// planeswalker token you control. Put N loyalty counters on it.”"
///
/// N is read once, before the token is created. The choice is among the tokens on the battlefield
/// after the creation, with every replacement of it applied, and is asked only when there are
/// several. It is not a target. The new token has no loyalty until the counters are put on it,
/// and stays meanwhile, because state-based actions wait for the resolution to end (see CR
/// 704.3). With N of 0 it is put into the graveyard then (see CR 704.5i). The outcome is the token
/// chosen.
///
/// [CR 701.71a]: https://yawgatog.com/resources/magic-rules/#R70171a
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().amount(count)?;
    let mut empowered = Bitboard::EMPTY;
    for player in run.in_turn_order(Players::You) {
        let (game, resolution) = run.resolving();
        let mut jaces = jace_tokens(game, player);
        if jaces.is_empty() {
            let token = tokens::predefined(game.table, &JACE_TOKEN);
            let entry = tokens::TokenEntry::default();
            let created = tokens::create(game, player, token, L::Count::ONE, entry)?;
            tokens::link_to_source(game, resolution, created)?;
            jaces = jace_tokens(game, player);
        }
        if jaces.is_empty() {
            // An effect kept the token from being created under this player's control.
            continue;
        }
        // One token of a stack of identical ones is chosen, and parted from the rest.
        let prompt = Prompt::new(Purpose::EmpowerJace).most(1);
        let slot = choices::pick(game, resolution, player, jaces, prompt)?;
        let jace = game
            .state
            .permanent_at(slot)
            .expect("a Jace token on the battlefield");
        let by = Putter::effect(player);
        counters::add(game, jace, CounterKind::Loyalty, count, by)?;
        empowered.insert(slot);
    }
    Ok(Outcome::acted_on(run.state(), empowered))
}

/// The Jace planeswalker tokens `player` controls, whatever created them.
fn jace_tokens<L: Layout>(game: &Game<'_, L>, player: Seat) -> Bitboard<L::Slot> {
    let (s, t) = (game.state(), game.table());
    s.permanents().slots().filter(|slot| {
        s.controller(slot) == player
            && s.object(slot).is_token_permanent()
            && s.types(t, slot).contains(Types::PLANESWALKER)
            && s.has_subtype(t, slot, Subtype::Jace)
    })
}
