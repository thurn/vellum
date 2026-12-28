//! "If damage from a creature source is prevented this way, [this] deals that much damage to that
//! creature. If damage from a noncreature source is prevented this way, [this] deals that much damage
//! to the source's controller."
//!
//! Two players may each have such a shield. Damage that one deals the other is then prevented and
//! dealt back without end.
//!
//! Implements: none. The modules of damage and of `vellum_kernel::repeats` declare the rules.

use vellum_card::{Filter, Types, Words};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::combat::damage::{deal_to, source_controller, to_players, tokens_of};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::damage::accepts_source;
use crate::state::ObjectRef;

/// How often one source's damage is dealt back within itself before the game is a draw. Each time it
/// is no less than before, so nothing is wearing it down.
///
/// A player with another shield could end the loop by applying that one first (see CR 616.1). One who
/// has declined to this often is taken to go on declining, since the damage has to stop somewhere.
const ENDLESS: usize = 4;

/// [`KeywordEffect::ReflectPrevented`](vellum_card::KeywordEffect::ReflectPrevented): the spell deals
/// the amount it carries, which its shield prevented, to the source it carries if that is a creature,
/// and otherwise to the source's controller. "A creature source" is a source in any zone (see
/// CR 109.2c), and one that has left is read as it last existed (see CR 608.2h). A creature that is
/// not on the battlefield can be dealt no damage, and its controller is dealt none instead.
///
/// A stack of tokens is as many sources, each dealt what it would have dealt itself. Where another
/// shield took some of it first, some of them would have dealt 1 more than the others.
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let info = run.resolution().entry.info();
    let Some((source, amount)) = info.and_then(|info| Some((info.object?, info.amount))) else {
        return Ok(Outcome::NOTHING);
    };
    let game = run.game();
    if game.state.outcome().is_some() {
        return Ok(Outcome::NOTHING);
    }
    let again = |&&(from, before): &&(ObjectRef<L>, L::Count)| from == source && before <= amount;
    if game.sink.reflected.iter().filter(again).count() >= ENDLESS {
        // See CR 104.4b: "If a game that's not using the limited range of influence option (including
        // a two-player game) somehow enters a "loop" of mandatory actions, repeating a sequence of
        // events with no way to stop, the game is a draw."
        crate::sba::reveal_face_down(game.state, game.sink);
        game.state.end_game(crate::decision::Outcome::Draw);
        return Ok(Outcome::NOTHING);
    }
    game.sink.reflected.push((source, amount));
    let dealt = deal_back(run, source, amount);
    run.game().sink.reflected.pop();
    dealt
}

/// Deals `amount` to `source`, or to its controller.
fn deal_back<L: Layout>(
    run: &mut Run<'_, '_, L>,
    source: ObjectRef<L>,
    amount: L::Count,
) -> Result<Outcome<L>, Full> {
    let you = run.resolution().controller();
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let creature = Filter::Types(Types::CREATURE);
    if !accepts_source(game.state, game.table, creature, source, you, &Words::NONE) {
        let controller = PlayerSet::only(source_controller(game.state, source));
        let there = game
            .state
            .players()
            .filter(|player| controller.contains(player));
        return to_players(run, there, amount);
    }
    if game.state.permanent(source).is_none() {
        return Ok(Outcome::NOTHING);
    }
    let tokens = tokens_of(game.state, source);
    let (each, one_more) = (amount.to_u64() / tokens, amount.to_u64() % tokens);
    if one_more > 0 {
        let more = (game.state).split_token_stack(game.sink, source.slot, one_more)?;
        let amount = L::Count::try_from_u64(each + 1).ok_or_else(Full::here)?;
        deal_to(run, None, Some(Bitboard::single(more)), None, amount)?;
    }
    let each = L::Count::try_from_u64(each).ok_or_else(Full::here)?;
    deal_to(run, None, Some(Bitboard::single(source.slot)), None, each)
}
