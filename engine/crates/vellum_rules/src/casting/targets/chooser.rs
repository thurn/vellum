//! A target that an opponent of the spell's controller chooses: "of an opponent's choice they
//! control" ([`vellum_card::TargetSpec::chosen_by_opponent`]).
//!
//! Implements: none. Says who chooses; the parent module owns the rules.

use super::{TargetSet, target_options};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Prompt;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{CastStep, Casting, State};
use crate::table::GameTable;
use vellum_card::prompt::Purpose;

/// The opponents who control a permanent that `c` could choose for its current spec.
fn choosers<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> PlayerSet {
    let objects = target_options(s, t, c).objects;
    s.opponents_of(c.player)
        .filter(|of| !objects.filter(|slot| s.controller(slot) == of).is_empty())
}

/// Has the opponent who is to choose the current target choose it, first asking the caster
/// which one that is where more than one could (see CR 601.2c). `c` is at the start of the
/// spec. It stays the caster's casting: only the question is another player's. Where no opponent
/// could choose, it is left as it is.
#[cold]
#[inline(never)]
pub(in crate::casting) fn hand_over<L: Layout>(s: &State<L>, t: &GameTable, c: &mut Casting<L>) {
    let choosers = choosers(s, t, c);
    if choosers.count() > 1 {
        c.step = CastStep::TargetChooser;
    } else if let Some(only) = choosers.in_seat_order().next() {
        c.step = CastStep::OpponentTarget(only);
    }
}

/// Whether some opponent could still choose the target of the current spec.
pub(in crate::casting) fn any<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> bool {
    !choosers(s, t, c).is_empty()
}

/// Which opponent chooses the target.
#[cold]
#[inline(never)]
pub(in crate::casting) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for opponent in choosers(s, t, c).in_seat_order() {
        options.push(Opt::Player(opponent))?;
    }
    let entry = crate::casting::steps::top(s);
    let about = entry
        .object()
        .or_else(|| entry.source())
        .map_or(Bitboard::EMPTY, |o| Bitboard::single(o.slot));
    let prompt = Prompt::new(Purpose::ChoosePlayer);
    Ok(Decision::options(c.player, DecisionKind::ChooseObject, options, prompt).about(about))
}

/// The opponent the caster chose now chooses the target.
pub(in crate::casting) fn choose<L: Layout>(c: &mut Casting<L>, option: Option<Opt<L>>) {
    let Some(Opt::Player(opponent)) = option else {
        unreachable!("an opponent to choose the target");
    };
    c.step = CastStep::OpponentTarget(opponent);
}

/// `c` as `chooser`, an opponent of its caster, is asked for its one target.
pub(in crate::casting) fn asked<L: Layout>(c: &Casting<L>, chooser: Seat) -> Casting<L> {
    Casting {
        player: chooser,
        step: CastStep::Target { left: 1 },
        ..*c
    }
}

/// Keeps, once an opponent is the one choosing, only the permanents that player controls.
#[cold]
#[inline(never)]
pub(super) fn narrow<L: Layout>(s: &State<L>, chooser: Seat, caster: Seat, set: &mut TargetSet<L>) {
    if chooser != caster {
        set.objects = set.objects.filter(|slot| s.controller(slot) == chooser);
    }
}
