//! The order in which copies made together go on the stack: those of several spells ("copy each of
//! those spells twice"), and those of one spell that each have a target of their own ("copy that
//! spell for each other creature you control that the spell could target").
//!
//! Implements: none. The parent module declares the copying of spells (see CR 405.3).

use vellum_card::ModePicks;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Copies, TARGETED_BATCH_CAP};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::decision::{Candidates, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::query::Copiable;
use crate::state::{Shares, StackEntry};

/// A spell on the stack that is copied, as it was before any of the copies was made.
pub(super) struct Original<L: Layout> {
    entry: StackEntry<L>,
    what: Copiable<L>,
    modes: ModePicks,
    shares: Shares<L>,
    /// How many of its copies are still to make.
    left: u64,
}

impl<L: Layout> Original<L> {
    pub(super) fn new(
        entry: StackEntry<L>,
        what: Copiable<L>,
        modes: ModePicks,
        shares: Shares<L>,
    ) -> Self {
        Original {
            entry,
            what,
            modes,
            shares,
            left: 0,
        }
    }

    fn slot(&self) -> Option<L::Slot> {
        self.entry.spell().map(|spell| spell.slot)
    }
}

/// Makes the copies of each of `originals`, which `copies` counts for each, in an order that their
/// controller chooses (see [CR 405.3]): "If an effect puts two or more objects on the stack at the
/// same time, those controlled by the active player are put on lowest, followed by each other
/// player's objects in APNAP order (see rule 101.4). If a player controls more than one of these
/// objects, that player chooses their relative order on the stack." The player says which spell to
/// copy next, and chooses that copy's targets, while two or more have copies left to make, so the
/// copies of one may go between those of another. Each goes over the copies before it.
///
/// Past [`TARGETED_BATCH_CAP`] copies of each, all of one spell's go on the stack together: a player
/// asked for each would never finish.
///
/// [CR 405.3]: https://yawgatog.com/resources/magic-rules/#R4053
#[cold]
#[inline(never)]
pub(super) fn make<L: Layout>(
    run: &mut Run<'_, '_, L>,
    copies: &Copies<L>,
    mut originals: Vec<Original<L>>,
    made: &mut Bitboard<L::Slot>,
) -> Result<(), Stop> {
    let total = copies.count.to_u64();
    if total == 0 || originals.is_empty() {
        return Ok(());
    }
    for original in &mut originals {
        original.left = total;
    }
    let apart = total <= TARGETED_BATCH_CAP;
    while !originals.is_empty() {
        let place = if originals.len() == 1 {
            0
        } else {
            let mut candidates = Bitboard::EMPTY;
            for slot in originals.iter().filter_map(Original::slot) {
                candidates.insert(slot);
            }
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::CopyOrder).most(1);
            let next = choices::pick(game, resolution, copies.controller, candidates, prompt)?;
            (originals.iter())
                .position(|original| original.slot() == Some(next))
                .expect("one of the spells left to copy")
        };
        let number = if apart && originals.len() > 1 {
            1
        } else {
            originals[place].left
        };
        let original = &mut originals[place];
        let count = L::Count::try_from_u64(number).ok_or_else(Full::here)?;
        copies.of_count(count).make(
            run,
            &original.entry,
            original.what,
            original.modes,
            &original.shares,
            made,
        )?;
        original.left -= number;
        if original.left == 0 {
            originals.remove(place);
        }
    }
    Ok(())
}

/// What the next copy of a spell targets.
pub(super) enum NextAim<L: Layout> {
    Permanent(L::Slot),
    Player(Seat),
}

/// The permanent among `left`, or the player among `players`, that the next copy of a spell targets, where the effect makes one
/// copy for each. `controller` chooses the order in which the copies go on the stack (see
/// CR 405.3), so the first permanent taken is the target of the copy that resolves last. While
/// every permanent left is interchangeable, their order changes nothing and is not asked: the
/// copies then resolve in the order the permanents entered the battlefield.
///
/// The candidates are every permanent left, interchangeable ones too, so that the player arranges
/// all the copies at once. Any players come before them, by seat.
#[cold]
#[inline(never)]
pub(super) fn next_target<L: Layout>(
    run: &mut Run<'_, '_, L>,
    controller: Seat,
    left: Bitboard<L::Slot>,
    players: PlayerSet,
) -> Result<NextAim<L>, Stop> {
    let prompt = Prompt::new(Purpose::CopyTargetOrder).most(1);
    if !players.is_empty() {
        let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
        for player in players.in_seat_order() {
            options.push(Opt::Player(player))?;
        }
        Candidates::<L>::extend_options(&mut options, left, |out, slot| {
            out.push(Opt::Object(slot))
        })?;
        let options = options.as_slice().iter().copied();
        let (game, resolution) = run.resolving();
        let kind = DecisionKind::ChooseObject;
        let none = Bitboard::EMPTY;
        let next = choices::option(game, resolution, controller, kind, options, prompt, none)?;
        if let Opt::Player(player) = next {
            return Ok(NextAim::Player(player));
        }
        let Opt::Object(slot) = next else {
            unreachable!("only players and permanents are offered");
        };
        return Ok(NextAim::Permanent(slot));
    }
    let candidates = if crate::engine::collapse(run.state(), left).count() < 2 {
        (run.state().battlefield().iter().rev().copied())
            .find(|&slot| left.contains(slot))
            .map_or(left, Bitboard::single)
    } else {
        left
    };
    let (game, resolution) = run.resolving();
    let next = choices::pick_prepared(
        game,
        resolution,
        controller,
        candidates,
        prompt,
        Bitboard::EMPTY,
    )?;
    Ok(NextAim::Permanent(next))
}

impl<L: Layout> Copies<L> {
    /// The same copies, but `count` of each.
    fn of_count(&self, count: L::Count) -> Self {
        Copies {
            count,
            controller: self.controller,
            addition: self.addition,
            loyalty: self.loyalty,
            words: self.words,
            new_targets: self.new_targets,
        }
    }
}
