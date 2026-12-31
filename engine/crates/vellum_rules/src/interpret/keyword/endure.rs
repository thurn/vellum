//! Endure ([CR 701.63]).
//!
//! [CR 701.63]: https://yawgatog.com/resources/magic-rules/#R70163

use vellum_card::{Amount, CardDef, Objects, Players, Prompt, Purpose};
use vellum_kernel::reference::Permanent;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::scene::Known;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::{CounterKind, Zone};
use crate::zones::{
    counters::{self, Putter},
    tokens,
};

/// [`KeywordEffect::Endure`](vellum_card::KeywordEffect::Endure) ([CR 701.63a]): "Certain
/// abilities instruct a permanent to endure N. To do so, that permanent’s controller creates an
/// N/N white Spirit creature token unless they put N +1/+1 counters on that permanent." Its
/// controller, who need not control the ability, chooses as the ability resolves. Enduring 0
/// does nothing ([CR 701.63b]): "If a permanent is instructed to endure 0, nothing happens. No
/// counters are put on that permanent and no tokens are created."
///
/// Several permanents endure one after another, each player's in turn order and in the order
/// they entered the battlefield. A permanent that has left the battlefield can't have counters
/// put on it, so the player who last controlled it (see [CR 608.2h]) creates the token without
/// being asked: "if it’s no longer in that zone, or if the effect has moved it from a public zone
/// to a hidden zone, the effect uses the object’s last known information." The outcome is the
/// permanents that got counters and the tokens.
///
/// [CR 701.63a]: https://yawgatog.com/resources/magic-rules/#R70163a
/// [CR 701.63b]: https://yawgatog.com/resources/magic-rules/#R70163b
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    count: Amount,
    token: &'static CardDef,
) -> Result<Outcome<L>, Stop> {
    let n = run.scene().amount(count)?;
    if n.is_zero() {
        return Ok(Outcome::NOTHING);
    }
    let named = run.scene().objects(objects) & run.state().in_zone(Zone::Battlefield);
    let left = last_controller(run, objects);
    let mut done = Bitboard::EMPTY;
    for player in run.in_turn_order(Players::EachPlayer) {
        let state = run.state();
        let mut theirs = state.permanents_in(named.filter(|slot| state.controller(slot) == player));
        while let Some(permanent) = run.state().next_permanent(&mut theirs) {
            done |= endure(run, player, permanent, n, token)?;
        }
        let mine = |known: &&Known<L>| known.controller == player;
        let moved = run.scene().moved(objects).filter(mine).count();
        for _ in 0..moved + usize::from(left == Some(player)) {
            done |= create(run, player, n, L::Count::ONE, token)?;
        }
    }
    Ok(Outcome::acted_on(run.state(), done))
}

/// `player`, who controls `permanent`, puts `n` +1/+1 counters on it or creates the token.
/// Returns what they did it to.
fn endure<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    permanent: Permanent<L>,
    n: L::Count,
    token: &'static CardDef,
) -> Result<Bitboard<L::Slot>, Stop> {
    let about = Bitboard::single(permanent.slot());
    let most = u16::try_from(n.to_u64()).unwrap_or(u16::MAX);
    let prompt = Prompt::new(Purpose::Endure).most(most);
    let (game, resolution) = run.resolving();
    if choices::yes_no(game, resolution, player, prompt, about)? {
        // Enduring is an effect's instruction, so an effect puts the counters.
        let by = Putter::effect(player);
        counters::add(game, permanent, CounterKind::PlusOne, n, by)?;
        return Ok(about);
    }
    // Identical tokens kept as one stack each endure, and their controller answers for all.
    let each = run.state().multiplicity(permanent.slot());
    let each = L::Count::try_from_u64(each).ok_or(Full::here())?;
    Ok(create(run, player, n, each, token)?)
}

/// `player` creates `count` N/N tokens, N being `n`.
fn create<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    n: L::Count,
    count: L::Count,
    token: &'static CardDef,
) -> Result<Bitboard<L::Slot>, Full> {
    let game = run.game();
    let what = tokens::predefined(game.table, token);
    let created = tokens::create_sized(game, player, what, count, n)?;
    let (game, resolution) = run.resolving();
    tokens::link_to_source(game, resolution, created)?;
    Ok(created)
}

/// Who last controlled the ability's source or the object it triggered on, if `objects` names
/// that and it has left the battlefield or phased out. The row was kept as it left
/// (`stack::trigger::look_back`); one that left before the ability triggered has none, and is
/// taken to have been the ability's controller's. A target the effect moved is none of these:
/// `Scene::moved` holds its controller.
fn last_controller<L: Layout>(run: &Run<'_, '_, L>, objects: Objects) -> Option<Seat> {
    if matches!(objects, Objects::Target(_)) {
        return None;
    }
    let left = if objects == Objects::This {
        run.resolution().source()?
    } else {
        run.scene().departed(objects)?
    };
    if run.state().is_present(left) {
        return None;
    }
    let row = run.state().last_known(left);
    Some(row.map_or(run.you(), |row| row.derived.controller))
}
