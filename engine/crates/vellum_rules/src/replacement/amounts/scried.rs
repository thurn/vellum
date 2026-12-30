//! How many cards a player scries once the effects that add to the number have applied.
//!
//! Implements: none. Rule 614 belongs to `replacement`, and scrying to `actions::scry`.

use vellum_card::{Ability, Replaced, Replacement};

use super::AppliedBefore;
use crate::continuous::layers;
use crate::filter::is_for;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::ReplacementKind;
use crate::replacement::replacements;
use crate::replacement::tokens::{self, Candidate, Candidates, Change, Origin, OriginIn};
use crate::state::State;
use crate::table::GameTable;

/// What a scry becomes once replacement effects apply.
pub(crate) enum Scried<L: Layout> {
    /// The player scries this many cards.
    Scry(u32),
    /// The player draws this many cards instead ([`Replacement::draws_instead_of_scrying`]). The
    /// ability is recorded as applied while they are drawn.
    Draw(u32, AppliedBefore<L>),
}

/// What becomes of a scry where an instruction has `player` scry `n`, which is not zero
/// ([`Replacement::scries_plus`], [`Replacement::draws_instead_of_scrying`]). Each effect
/// applies once (see [CR 614.5]): "A replacement effect doesn’t invoke itself repeatedly; it
/// gets only one opportunity to affect an event or any modified events that may replace that
/// event." One AND in a game with no such card.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[inline]
pub(crate) fn scried<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    n: u32,
) -> Result<Scried<L>, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Scry) {
        return Ok(Scried::Scry(n));
    }
    scry_replaced(game, player, n)
}

/// [`scried`] in a game with a card that replaces scries. Where all the effects left add cards,
/// their order changes nothing and nobody is asked. Where one draws instead, the player scrying
/// chooses which applies first ([CR 616.1]): "the affected player chooses one to apply". Once
/// the scry is replaced by drawing it is no longer a scry (see [CR 614.6]).
///
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
#[cold]
#[inline(never)]
fn scry_replaced<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    mut n: u32,
) -> Result<Scried<L>, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let mut applied = tokens::Applied::<L>::default();
    loop {
        let done = (applied.as_slice(), game.sink.applied.as_slice());
        let found = scry_changes(game.state(), game.table, player, done)?;
        let changes = || found.iter().flatten().map(|found| found.change);
        if !changes().any(|change| change == Change::DrawInstead) {
            for change in changes() {
                if let Change::Plus(more) = change {
                    n = n.checked_add(more.into()).ok_or_else(Full::here)?;
                }
            }
            return Ok(Scried::Scry(n));
        }
        let next = tokens::choose(game.state, game.table, game.sink, player, found.as_slice())?
            .expect("a scry replacement to apply");
        applied.push(Some(next.from))?;
        match next.change {
            Change::Plus(more) => n = n.checked_add(more.into()).ok_or_else(Full::here)?,
            Change::DrawInstead => {
                let Origin::Ability(slot, ability) = next.from else {
                    unreachable!("a static ability replaces a scry with drawing");
                };
                let by = (game.state.object_ref(slot), ability);
                return Ok(Scried::Draw(n, by));
            }
            _ => unreachable!("the card table admits no other change of scrying"),
        }
    }
}

/// The effects on the battlefield that change a scry of `player` and are neither among `applied`
/// nor among `before`, those that applied to an event this scry is part of (see CR 614.5).
fn scry_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (applied, before): (&[Option<OriginIn<L>>], &[AppliedBefore<L>]),
) -> Result<Candidates<L>, Full> {
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Scry(players),
            rewrite,
        } if is_for(&players, player, s.controller(slot)) => Change::of(rewrite),
        _ => None,
    };
    let mut found = Candidates::<L>::default();
    for (slot, ability, a, change) in replacements(s, t, ReplacementKind::Scry, pick) {
        let from = Origin::Ability(slot, ability);
        if !applied.contains(&Some(from)) && !before.contains(&(s.object_ref(slot), ability)) {
            crate::coverage::hit(a);
            found.push(Some(Candidate { from, change }))?;
        }
    }
    Ok(found)
}
