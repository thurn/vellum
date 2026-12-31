//! The order in which copies made together go on the stack: those of several spells or abilities
//! ("copy each of those spells twice"), and those of one spell that each have a target of their own
//! ("copy that spell for each other creature you control that the spell could target").
//!
//! Implements: none. The parent module declares the copying of spells (see CR 405.3).

use vellum_card::ModePicks;
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::stacks::TriggerBatch as _;

use super::{Copies, TARGETED_BATCH_CAP};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::decision::{Candidates, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::{Layout, Queue as _, index};
use crate::query::Copiable;
use crate::replacement::extra_spell_copies;
use crate::state::{AbilityTarget, Shares, StackEntry, State, Target};

/// A spell or ability on the stack that is copied, as it was before any of the copies was made.
pub(super) struct Original<L: Layout> {
    entry: StackEntry<L>,
    /// Its place on the stack, counted from the bottom.
    place: usize,
    /// The copiable values of a spell. An ability has none.
    what: Option<Copiable<L>>,
    modes: ModePicks,
    shares: Shares<L>,
    /// How many of its copies are still to make.
    left: u64,
    /// How many of them a replacement effect added, whose new targets are still to choose
    /// ([`Copies::make_some`]).
    extra: u64,
}

impl<L: Layout> Original<L> {
    /// The spell or ability `entry` at `place`, copied `times` times.
    pub(super) fn new(
        (place, entry): (usize, StackEntry<L>),
        what: Option<Copiable<L>>,
        modes: ModePicks,
        shares: Shares<L>,
        times: u64,
    ) -> Self {
        Original {
            entry,
            place,
            what,
            modes,
            shares,
            left: times,
            extra: 0,
        }
    }

    fn slot(&self) -> Option<L::Slot> {
        self.entry.spell().map(|spell| spell.slot)
    }

    /// Whether the copies of both do the same, so that their order changes nothing. How many
    /// alike abilities each entry stands for makes no difference.
    fn is_like(&self, other: &Self) -> bool {
        self.slot().is_none()
            && self.entry.batch.per_member() == other.entry.batch.per_member()
            && self.shares == other.shares
            && {
                let mut entry = self.entry.clone();
                entry.batch = other.entry.batch;
                entry == other.entry
            }
    }

    /// Follows the entry past one put on the stack at `inserted`, below or among the entries
    /// there, which moves up what was there.
    fn moved_up_from(&mut self, inserted: usize) {
        if self.place >= inserted {
            self.place += 1;
        }
        for target in self.entry.targets.as_mut_slice() {
            if let Some(AbilityTarget::At(place)) = target.as_ability()
                && place >= inserted
            {
                *target = Target::ability(target.spec(), place + 1);
            }
        }
    }
}

/// How many triggers or copies each entry on the stack stands for, from the bottom, in a layout
/// where one entry may stand for several.
struct Counts(Vec<u64>);

impl Counts {
    fn of<L: Layout>(s: &State<L>) -> Counts {
        if !L::Batch::SUPPORTED {
            return Counts(Vec::new());
        }
        Counts(s.stack().iter().map(|entry| entry.batch.count()).collect())
    }

    /// Follows `originals` to where they are now. A new target that is one of several alike
    /// abilities becomes an entry of its own just above the rest
    /// ([`State::peel_stack_entry`]), and that is all that changes the entries below the copies.
    fn follow<L: Layout>(&mut self, s: &State<L>, originals: &mut [&mut Vec<Original<L>>]) {
        let now = Counts::of(s);
        while let Some(place) =
            (0..self.0.len()).find(|&place| now.0.get(place) != Some(&self.0[place]))
        {
            debug_assert!(self.0[place] > 1, "only an entry of several is parted");
            self.0[place] -= 1;
            self.0.insert(place + 1, 1);
            for original in originals.iter_mut().flat_map(|group| group.iter_mut()) {
                original.moved_up_from(place + 1);
            }
        }
        *self = now;
    }
}

/// Makes the copies of each of `originals`, in an order that their
/// controller chooses (see [CR 405.3]): "If an effect puts two or more objects on the stack at the
/// same time, those controlled by the active player are put on lowest, followed by each other
/// player's objects in APNAP order (see rule 101.4). If a player controls more than one of these
/// objects, that player chooses their relative order on the stack." The player says which spell or
/// ability to copy next, and chooses that copy's targets, while two or more have copies left to
/// make, so the copies of one may go between those of another. Each goes over the copies before it.
/// The copies of `then` go over all of them, in an order chosen the same way.
///
/// Past [`TARGETED_BATCH_CAP`] copies of one, all of one's go on the stack together: a player
/// asked for each would never finish.
///
/// [CR 405.3]: https://yawgatog.com/resources/magic-rules/#R4053
#[cold]
#[inline(never)]
pub(super) fn make<L: Layout>(
    run: &mut Run<'_, '_, L>,
    copies: &Copies<L>,
    mut originals: Vec<Original<L>>,
    mut then: Vec<Original<L>>,
    made: &mut Bitboard<L::Slot>,
) -> Result<(), Stop> {
    if originals.is_empty() && then.is_empty() {
        return Ok(());
    }
    add_extra(run, copies, &mut originals)?;
    let mut counts = Counts::of(run.state());
    make_group(run, copies, &mut originals, &mut then, &mut counts, made)?;
    make_group(run, copies, &mut then, &mut Vec::new(), &mut counts, made)
}

/// Adds to each of `originals`, spells or none, the extra copies that replacement effects have the
/// copies' controller make ([`extra_spell_copies`]). An original that is an entry of several alike
/// spells is each of them copied, and gets extra copies for each.
fn add_extra<L: Layout>(
    run: &mut Run<'_, '_, L>,
    copies: &Copies<L>,
    originals: &mut [Original<L>],
) -> Result<(), Full> {
    let each = copies.count.to_u64();
    if originals.is_empty() || each == 0 {
        return Ok(());
    }
    let extra = extra_spell_copies(run.game(), copies.controller)?;
    for original in originals {
        let spells = original.left / each;
        original.extra = extra.checked_mul(spells).ok_or_else(Full::here)?;
        original.left = (original.left.checked_add(original.extra)).ok_or_else(Full::here)?;
    }
    Ok(())
}

/// The copies of `originals`, while those of `later` wait.
fn make_group<L: Layout>(
    run: &mut Run<'_, '_, L>,
    copies: &Copies<L>,
    originals: &mut Vec<Original<L>>,
    later: &mut Vec<Original<L>>,
    counts: &mut Counts,
    made: &mut Bitboard<L::Slot>,
) -> Result<(), Stop> {
    originals.retain(|original| original.left > 0);
    let apart = (originals.iter()).all(|original| original.left <= TARGETED_BATCH_CAP);
    while !originals.is_empty() {
        let next = next(run, copies.controller, originals)?;
        // A new target among alike abilities moves the entries above it, and so may move a target
        // of the next copy.
        let aims_at_ability = |original: &Original<L>| {
            (original.entry.targets.as_slice().iter()).any(|target| target.as_ability().is_some())
        };
        let number = if apart && (originals.len() > 1 || aims_at_ability(&originals[next])) {
            1
        } else {
            originals[next].left
        };
        let original = &mut originals[next];
        if let Some(what) = original.what {
            copies.make_some(
                run,
                &original.entry,
                what,
                original.modes,
                &original.shares,
                made,
                number,
                &mut original.extra,
            )?;
        } else {
            let (modes, shares) = (original.modes, &original.shares);
            copies.make_abilities(run, &original.entry, modes, shares, number)?;
        }
        original.left -= number;
        if original.left == 0 {
            originals.remove(next);
        }
        if L::Batch::SUPPORTED {
            counts.follow(run.state(), &mut [&mut *originals, &mut *later]);
        }
    }
    Ok(())
}

/// The place in `originals`, all spells or all abilities, of the one that `controller` copies next.
/// Nothing is asked where only one is left, or where all are alike.
fn next<L: Layout>(
    run: &mut Run<'_, '_, L>,
    controller: Seat,
    originals: &[Original<L>],
) -> Result<usize, Stop> {
    let (first, rest) = originals.split_first().expect("one left to copy");
    if rest.iter().all(|other| other.is_like(first)) {
        return Ok(0);
    }
    let prompt = Prompt::new(Purpose::CopyOrder).most(1);
    if first.slot().is_none() {
        // The top of the stack first, as an ability's targets among abilities are listed.
        let options =
            (originals.iter().rev()).map(|original| Opt::Ability(index::<L>(original.place)));
        let (game, resolution) = run.resolving();
        let kind = DecisionKind::ChooseObject;
        let none = Bitboard::EMPTY;
        let next = choices::option(game, resolution, controller, kind, options, prompt, none)?;
        return Ok((originals.iter())
            .position(|original| Opt::Ability(index::<L>(original.place)) == next)
            .expect("one of the abilities left to copy"));
    }
    let mut candidates = Bitboard::EMPTY;
    for slot in originals.iter().filter_map(Original::slot) {
        candidates.insert(slot);
    }
    let (game, resolution) = run.resolving();
    let next = choices::pick(game, resolution, controller, candidates, prompt)?;
    Ok((originals.iter())
        .position(|original| original.slot() == Some(next))
        .expect("one of the spells left to copy"))
}

/// What the next copy of a spell targets.
#[derive(Clone, Copy, PartialEq, Eq)]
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
/// all the copies at once. Any players come before them, by seat. With `differ`, the copies are not
/// alike though their targets are, as one may still get another target, so the order is asked.
#[cold]
#[inline(never)]
pub(super) fn next_target<L: Layout>(
    run: &mut Run<'_, '_, L>,
    controller: Seat,
    left: Bitboard<L::Slot>,
    players: PlayerSet,
    differ: bool,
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
    let candidates = if !differ
        && crate::engine::collapse(run.state(), left)
            .one_per_stack()
            .count()
            < 2
    {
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
