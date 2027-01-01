//! Durations bound to the source of what is resolving: "for as long as [this permanent]
//! ...", whose effects start only if the duration has begun ([`bound_source`]), held by the
//! source.
//!
//! Implements: CR 611.2b

use vellum_kernel::Number as _;
use vellum_kernel::reference::{Permanent, Permanents};
use vellum_kernel::store::SeatBoundKind;

use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::resolution::Resolution;
use crate::state::{Continuous, Duration, State};
use crate::table::{Capability, GameTable};

use super::layers;

/// The source of what is resolving, if a duration bound to it begins now ([CR 611.2b]):
/// "If the 'for as long as' duration never starts, the effect does nothing. Similarly, if
/// that duration ends before the moment the effect would first be applied and doesn't begin
/// again during that spell or ability's resolution, the effect does nothing. It doesn't start
/// and immediately stop again, and it doesn't last forever." The source is the same object it
/// was as the ability was put on the stack (see CR 400.7), still on the battlefield, tapped
/// if the duration asks that, and controlled by the player the duration names if it asks
/// that. `None` for a duration not bound to a source.
///
/// [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
pub(super) fn bound_source<L: Layout>(
    game: &Game<'_, L>,
    resolution: &Resolution<'_, L>,
    duration: Duration,
) -> Option<Permanent<L>> {
    let source = resolution.entry.source()?;
    let s = &*game.state;
    if !s.is_current(source) {
        return None;
    }
    let permanent = s.permanent_at(source.slot)?;
    // "If [it] stops being tapped before its ability resolves, even if it becomes tapped again right
    // away", the duration ended before the effect would first be applied.
    let tapped = s.object(source.slot).is_tapped() && !resolution.entry.modes.source_untapped();
    let holds = match duration {
        Duration::WhileSourceHere | Duration::UntilSourceLeaves => true,
        Duration::WhileSourceTapped | Duration::WhileSourceTappedAndMatches => tapped,
        Duration::Seated(bound) => {
            let controls = s.controller(source.slot) == bound.seat();
            match bound.kind() {
                SeatBoundKind::YouControlSource => controls,
                SeatBoundKind::YouControlSourceTapped => controls && tapped,
                SeatBoundKind::NextTurn
                | SeatBoundKind::NextEndStep
                | SeatBoundKind::EndOfNextTurn
                | SeatBoundKind::DuringNextTurn
                | SeatBoundKind::EndOfNextUpkeep
                | SeatBoundKind::NextUpkeep
                | SeatBoundKind::NextUntapStep
                | SeatBoundKind::NextTurnsCombat
                // The crown keeps it going, not the source ([`beginning_for`]).
                | SeatBoundKind::Monarch => false,
            }
        }
        Duration::EndOfTurn
        | Duration::Indefinite
        | Duration::WhileControlled
        | Duration::WhileAttached
        | Duration::EndOfCombat
        | Duration::ControllersNextCombat
        | Duration::ControllersNextTurn
        | Duration::ControllersTurn
        | Duration::WhileStaticApplies
        | Duration::WhileFullText
        | Duration::UntilAnotherExiled
        | Duration::UntilCastFromExile
        | Duration::WhileCounter
        | Duration::WhileTapped
        | Duration::WhileSuspected
        | Duration::WhileMatches
        | Duration::UntilNextEndStep
        | Duration::UntilTurnedFaceDown
        | Duration::AddedCombat
        | Duration::EndOfNextTurn
        | Duration::EndOfThisUpkeep
        | Duration::EndOfThisTurnsCombat
        | Duration::UntilPlayerCasts
        | Duration::EndOfTurnOrRolled
        | Duration::WhileTopOfLibrary
        // The attachment holds it, not the source ([`attachment`]).
        | Duration::WhileHolderAttached => false,
    };
    holds.then_some(permanent)
}

/// [`start`] for a duration bound to the source of what is resolving, out of line: the
/// effect starts held by the source only if the duration begins (see CR 611.2b at
/// [`bound_source`]); otherwise nothing starts.
#[cold]
#[inline(never)]
pub(super) fn start_bound<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    effect: Continuous<L>,
    duration: Duration,
) -> Result<(), Full> {
    let Some(source) = bound_source(game, resolution, duration) else {
        return Ok(());
    };
    start_held(game, resolution, source, effect, duration)
}

/// [`start_bound`] for an effect that `holder` holds, whose duration the caller has found to
/// begin.
#[cold]
#[inline(never)]
pub(super) fn start_held<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    holder: Permanent<L>,
    effect: Continuous<L>,
    duration: Duration,
) -> Result<(), Full> {
    (game.state).start_bound(holder, resolution.entry.card(), effect, duration)?;
    layers::refresh(game.state, game.table, game.sink)?;
    crate::game::designations::check_permanents(game.state, game.table, game.sink)
}

/// Those of `permanents` for which `duration` begins now (see CR 611.2b at [`bound_source`]),
/// asked before the instruction does anything, out of line: all or none for a duration bound to
/// the source, or those that also compare with it as they must
/// ([`Duration::WhileSourceTappedAndMatches`]), for one that a counter keeps going ([`Duration::WhileCounter`]) each that has such
/// a counter, for one that a quality keeps going ([`Duration::WhileMatches`]) each that has it, for
/// one that a player's crown keeps going all if they are the monarch, and for one that an attachment, `holder`, keeps going
/// ([`Duration::WhileHolderAttached`]) the permanent it is attached to.
#[cold]
#[inline(never)]
pub(super) fn beginning_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    duration: Duration,
    holder: Option<Permanent<L>>,
    permanents: Permanents<L>,
) -> Permanents<L> {
    if duration == Duration::WhileHolderAttached {
        return hosts_of(run, holder, permanents);
    }
    if let Some((SeatBoundKind::Monarch, player)) = duration.seated() {
        return if run.state().holder(vellum_card::PlayerDesignation::Monarch) == Some(player) {
            permanents
        } else {
            Permanents::default()
        };
    }
    if duration == Duration::WhileMatches {
        let (game, resolution) = run.resolving();
        let (state, table, card) = (&*game.state, game.table, resolution.entry.card());
        return permanents.filter(|slot| state.keeps_matching(table, card, slot));
    }
    if duration == Duration::WhileSourceTappedAndMatches {
        let (game, resolution) = run.resolving();
        let Some(source) = bound_source(game, resolution, duration) else {
            return Permanents::default();
        };
        let (state, table, card) = (&*game.state, game.table, resolution.entry.card());
        return permanents
            .filter(|slot| state.keeps_matching_source(table, card, source.slot(), slot));
    }
    if duration != Duration::WhileCounter {
        return if bound_source_begins(run, duration) {
            permanents
        } else {
            Permanents::default()
        };
    }
    let (game, resolution) = run.resolving();
    let kind = game.table.kept_by_counter(resolution.entry.card());
    let state = &*game.state;
    permanents.filter(|slot| kind.is_some_and(|kind| !state.counters_of(slot, kind).is_zero()))
}

/// Ends the effects that last "for as long as that creature is enchanted" on permanents that no
/// longer are (see CR 611.2b at [`bound_source`]), and brings the layer results up to date. Called
/// with fresh layer results as permanents leave the battlefield and as attachments move, so that an
/// effect ends even if the same resolution enchants the creature again. The state-based checks end
/// the others. One test of the table in a game with no such duration.
#[inline]
pub(crate) fn settle_unmatched<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if t.can(Capability::BoundDurations) && s.end_unmatched(t) {
        layers::refresh(s, t, sink)?;
    }
    Ok(())
}

/// Ends the effects that last "for as long as it has a [kind] counter on it" on permanents that
/// have lost their last such counter (see CR 611.2b at [`bound_source`]), and brings the layer
/// results up to date. Called as counters are removed, so that an effect ends even if the same
/// resolution puts another such counter on the permanent. One test of the table in a game with no
/// such duration.
#[inline]
pub(crate) fn settle_without_counters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    kind: vellum_card::CounterKind,
) -> Result<(), Full> {
    if t.can(Capability::BoundDurations)
        && s.counters_of(slot, kind).is_zero()
        && s.end_without_counters(t)
    {
        layers::refresh(s, t, sink)?;
    }
    Ok(())
}

/// Whether a duration bound to the source of what `run` resolves begins now
/// ([`bound_source`]), asked before the instruction does anything, out of line.
#[cold]
#[inline(never)]
pub(super) fn bound_source_begins<L: Layout>(run: &mut Run<'_, '_, L>, duration: Duration) -> bool {
    let (game, resolution) = run.resolving();
    bound_source(game, resolution, duration).is_some()
}

/// `duration` as a [`vellum_card::Effect::Modify`] of an ability `you` control says it, with the
/// player whose crown keeps it going (see CR 611.2b at [`bound_source`]) or whose next untap step
/// ends it (see CR 611.2a) found as the effect begins. `None` if there is no such player, so that the effect does nothing.
#[inline]
pub(super) fn of_modification<L: Layout>(
    run: &mut Run<'_, '_, L>,
    duration: vellum_card::Duration,
    you: Seat,
) -> Option<Duration> {
    if let vellum_card::Duration::WhileMonarch(players) = duration {
        run.one(*players).map(Duration::while_monarch)
    } else if let vellum_card::Duration::UntilTheirNextUntapStep(players) = duration {
        run.one(*players).map(Duration::until_next_untap_step)
    } else {
        Some(super::lasting(duration, you))
    }
}

/// The permanent other than the source that keeps an effect of `duration` going: the Aura or
/// Equipment of "for as long as that Aura is attached to it"
/// ([`vellum_card::Duration::WhileAttachedToIt`]), while it is the same permanent, or the
/// permanent of "for as long as that creature remains tapped"
/// ([`vellum_card::Duration::WhileTapped`]), if it is tapped as the effect would begin (see
/// CR 611.2b). `None` for any other duration, and where the named permanent can't hold it.
#[inline]
pub(super) fn named_holder<L: Layout>(
    run: &mut Run<'_, '_, L>,
    duration: vellum_card::Duration,
) -> Option<Permanent<L>> {
    let (objects, tapped) = if let vellum_card::Duration::WhileAttachedToIt(objects) = duration {
        (objects, false)
    } else if let vellum_card::Duration::WhileTapped(objects) = duration {
        (objects, true)
    } else {
        return None;
    };
    let slot = run.sole_permanent(*objects)?;
    if tapped && !run.state().object(slot).is_tapped() {
        return None;
    }
    run.state().permanent_at(slot)
}

/// Those of `permanents` that `holder` is attached to now: one, or none if the attachment has
/// moved or left, whose duration then never starts (see CR 611.2b at [`bound_source`]).
#[cold]
#[inline(never)]
pub(super) fn hosts_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    holder: Option<Permanent<L>>,
    permanents: Permanents<L>,
) -> Permanents<L> {
    let host = holder.and_then(|holder| run.state().object(holder.slot()).attached_to());
    permanents.filter(|slot| Some(slot) == host)
}
