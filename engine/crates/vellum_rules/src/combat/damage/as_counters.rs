//! Damage from a source with infect or wither, which is dealt as counters.
//!
//! Implements: none. The damage module declares the infect and wither rules.

use vellum_card::Keywords;
use vellum_kernel::Number as _;
use vellum_kernel::reference::Permanent;

use super::{CountersOn, Recipient};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::replacement::may_replace_counters;
use crate::state::{CounterKind, ObjectRef, State};
use crate::zones::counters::{self, Putter};

/// The controller of a source of damage, as it is or as it last existed (see CR 608.2h): a source
/// with infect or wither is there or has last known information, and so is a permanent whose
/// ability was waiting as it left, in a game that asks whose sources dealt damage. A card that left
/// another zone had no controller but its owner.
#[cold]
#[inline(never)]
pub(crate) fn source_controller<L: Layout>(s: &State<L>, source: ObjectRef<L>) -> Seat {
    let controller = if s.is_current(source) && !s.object(source.slot).is_phased_out() {
        s.controller_or_owner(source.slot)
    } else {
        s.last_known(source).map(|known| known.derived.controller)
    };
    let controller = controller.or_else(|| s.object(source.slot).owner());
    controller.unwrap_or_else(|| s.turn().active())
}

/// What damage from a source with infect or wither (its `keywords`) does instead of marking
/// damage or losing life, once its damage event has been noted. A creature dealt it gets that
/// many -1/-1 counters ([CR 120.3d]): "Damage dealt to a creature by a source with wither
/// and/or infect causes that source’s controller to put that many -1/-1 counters on that
/// creature." `counters_on` is that creature, if the permanent was one as it was dealt the
/// damage, and how many each of its tokens gets, which a stack of tokens divides. `by` is the
/// source's controller. A
/// player dealt damage by a source with infect gets poison counters ([CR 120.3b]): "Damage
/// dealt to a player by a source with infect causes that source’s controller to give the
/// player that many poison counters." A player who can't lose life still gets them. Counter
/// replacement effects apply to the -1/-1 counters, which a rule puts there rather than an
/// effect.
///
/// [CR 120.3b]: https://yawgatog.com/resources/magic-rules/#R1203b
/// [CR 120.3d]: https://yawgatog.com/resources/magic-rules/#R1203d
#[cold]
#[inline(never)]
pub(super) fn damage_counters<L: Layout>(
    game: &mut Game<'_, L>,
    to: Recipient<L>,
    counters_on: CountersOn<L>,
    amount: L::Count,
    keywords: Keywords,
    by: Seat,
) -> Result<(), Full> {
    match to {
        Recipient::Player(player) if keywords.contains(Keywords::INFECT) => {
            counters::give_player_counters(game, player, by, CounterKind::Poison, amount)?;
            Ok(())
        }
        Recipient::Player(_) => Ok(()),
        Recipient::Permanent(_) => {
            let Some((permanent, count)) = counters_on else {
                return Ok(());
            };
            if let Some(kept) = &mut game.sink.counters_of_damage {
                let on = ObjectRef::from(permanent);
                if let Some((.., all)) = kept.iter_mut().find(|(o, p, _)| (*o, *p) == (on, by)) {
                    *all = all.checked_add(count).ok_or_else(Full::here)?;
                } else {
                    kept.push((on, by, count));
                }
                return Ok(());
            }
            put(game, permanent, count, by)
        }
    }
}

fn put<L: Layout>(
    game: &mut Game<'_, L>,
    on: Permanent<L>,
    count: L::Count,
    by: Seat,
) -> Result<(), Full> {
    let by = Putter::other(by);
    counters::at_once::on_permanent(game, on, CounterKind::MinusOne, count, by)
}

/// Keeps the -1/-1 counters that damage puts from now until [`put_kept`], as those of several
/// sources that deal damage at the same time. An effect that replaces counters applies once to all
/// that one player's sources put on a permanent (see CR 120.4c), as Vizier of Remedies' ruling
/// says: "If multiple creatures with wither and/or infect deal damage to a creature at once, Vizier
/// of Remedies causes only one counter fewer to be put on that creature." Two ANDs where nothing
/// replaces counters.
#[inline]
pub(crate) fn keep<L: Layout>(s: &State<L>, sink: &mut Sink<L>) {
    if may_replace_counters(s) {
        sink.counters_of_damage = Some(Vec::new());
    }
}

/// Puts the counters kept since [`keep`] on the permanents that are still there, and returns `done`,
/// what was done since then. If that stopped, its counters are taken back with it, so those kept are
/// forgotten.
#[inline]
pub(crate) fn put_kept<L: Layout, T, E: From<Full>>(
    game: &mut Game<'_, L>,
    done: Result<T, E>,
) -> Result<T, E> {
    if let Some(kept) = game.sink.counters_of_damage.take()
        && done.is_ok()
    {
        put_all(game, kept)?;
    }
    done
}

#[cold]
#[inline(never)]
fn put_all<L: Layout>(
    game: &mut Game<'_, L>,
    kept: Vec<(ObjectRef<L>, Seat, L::Count)>,
) -> Result<(), Full> {
    for (on, by, count) in kept {
        if let Some(permanent) = game.state.permanent(on) {
            put(game, permanent, count, by)?;
        }
    }
    Ok(())
}
