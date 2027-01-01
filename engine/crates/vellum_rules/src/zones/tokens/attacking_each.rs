//! Token copies of one permanent that enter together, each attacking another player.
//!
//! Implements: none. Creates tokens under the rules its parent module declares.

use vellum_card::{Arrival, Objects, Players};
use vellum_kernel::Number as _;
use vellum_kernel::memos::Inherited;

use super::{as_copied, create_batch, inherited, this_card};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::{Layout, Queue as _};
use crate::state::AttackTarget;
use crate::zones::arrival;

/// Creates a token copy of the source of the resolving ability for each player of `attacked`, all in
/// one event, tapped and attacking that player or a planeswalker they control as its controller
/// chooses (see CR 508.4). None was declared as an attacker, so none triggers on attacking. A source
/// that has left is copied as it last existed on the battlefield (see CR 608.2h). Returns the
/// tokens.
///
/// An effect that has more tokens created gives each player's share more of them: two copies each
/// where twice that many are created. Any that are left over, and tokens that such an effect adds
/// beside the copies, are shared out from the first player on.
#[cold]
#[inline(never)]
pub(crate) fn create_copy_attacking_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    attacked: &[Seat],
) -> Result<Bitboard<L::Slot>, Stop> {
    let you = run.you();
    let source = run.permanents(Objects::This).slots().min(|slot| slot);
    let table = run.game().table;
    let (what, remembered) = match source {
        Some(slot) => (
            run.state().copiable_to_copy(slot),
            run.state().inherited(table, slot),
        ),
        None => (run.scene().departed_source_row()).map_or_else(
            || (this_card(run), Inherited::NOTHING),
            |row| (row.copiable, row.inherited),
        ),
    };
    let (game, resolution) = run.resolving();
    let kept = inherited(game.table, what, remembered);
    let what = as_copied(game.table, what);
    let creator = crate::replacement::creator(game, you)?;
    let mut each = Vec::with_capacity(attacked.len());
    for &player in attacked {
        let arrival = Arrival::attacking(Players::ThatPlayer);
        let them = PlayerSet::only(player);
        let arriving = arrival::plan(game, arrival, Default::default(), creator, them)?;
        each.push((player, arriving, Bitboard::EMPTY));
    }
    let Some((_, first, _)) = each.first() else {
        return Ok(Bitboard::EMPTY);
    };
    let entry = first.entry.inheriting(kept);
    let count = L::Count::try_from_u64(each.len() as u64).ok_or(Full::here())?;
    // Each attacks its own player, so they are never one stack of tokens.
    let tokens = create_batch(game, creator, what, count, entry, false)?;
    if entry.attacking.is_none() {
        return Ok(tokens);
    }
    let entering = what.as_entering(game.table);
    let ordered = game.state.in_game_order(game.table, tokens)?;
    let is_copy = |slot: L::Slot| game.state.copiable_to_copy(slot) == entering;
    let copies = ordered.iter().filter(|&&slot| is_copy(slot));
    let beside = ordered.iter().filter(|&&slot| !is_copy(slot));
    let players = each.len();
    for (i, &slot) in copies.chain(beside).enumerate() {
        each[i % players].2.insert(slot);
    }
    for &(player, _, theirs) in &each {
        let mut left = game.state.permanents_in(theirs);
        while let Some(token) = game.state.next_permanent(&mut left) {
            if game.state.object(token.slot()).is_attacking() {
                (game.state).choose_attacked(token, AttackTarget::Player(player));
            }
        }
    }
    // What each attacks can be read by a static ability.
    layers::refresh(game.state, game.table, game.sink)?;
    for (_, arriving, theirs) in &each {
        arrival::aim(game, resolution, creator, *theirs, arriving)?;
    }
    Ok(tokens)
}
