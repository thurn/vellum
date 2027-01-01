//! "Copy all spells you control, then copy all other activated and triggered abilities you control.
//! You may choose new targets for the copies."
//! ([`vellum_card::StackEffect::CopyControlledExceptSelf`]).
//!
//! Implements: none. Applies the parent module's rules to every spell and ability of a player.

use vellum_card::ModePicks;
use vellum_kernel::stacks::TriggerBatch as _;

use super::order::{self, Original};
use super::put::triggers_apart;
use super::{Copies, TARGETED_BATCH_CAP, casting, hand_to, refuses_copies, retarget_copy};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::EventKind;
use crate::state::{Shares, StackEntry, StackItem};
use crate::table::Capability;

/// Copies each spell that the resolving ability's controller controls, then each activated and
/// triggered ability they control but the resolving one, which has left the stack's list already
/// ([`crate::resolution::Resolution::entry`]). All of them are read before any copy is made, so
/// no copy is copied, and an ability that triggers on a copy waits until the resolution is over
/// (see CR 603.3). The spells' copies go on the stack first, so the abilities' resolve before them.
/// The controller orders the copies of each group and chooses their targets
/// ([`order::make`]). A mana ability never uses the stack (see [CR 605.3b]), so none is found there:
/// "An activated mana ability doesn’t go on the stack, so it can’t be targeted, countered, or
/// otherwise responded to." An entry that stands for several alike abilities or copies is copied as
/// many times. The outcome is the copies of spells.
///
/// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let table = run.game().table;
    let entry = &run.resolution().entry;
    let controller = entry.controller();
    let words = run.state().entry_words(entry);
    let copies = Copies {
        count: L::Count::from(1),
        controller,
        addition: None,
        loyalty: None,
        words,
        new_targets: true,
    };
    let (mut spells, mut abilities) = (Vec::new(), Vec::new());
    let s = run.state();
    for (place, original) in s.stack().iter().enumerate() {
        if original.controller() != controller || refuses_copies(table, original) {
            continue;
        }
        let modes = s.entry_modes(original);
        let shares = if table.can(Capability::DividesDamage) {
            s.stack_shares(place)
        } else {
            Shares::default()
        };
        let what = original.spell().map(|spell| s.copiable(spell.slot));
        let group = if what.is_some() {
            &mut spells
        } else {
            &mut abilities
        };
        let times = original.batch.count();
        let original = (place, original.clone());
        group.push(Original::new(original, what, modes, shares, times));
    }
    let mut made = Bitboard::EMPTY;
    order::make(run, &copies, spells, abilities, &mut made)?;
    Ok(Outcome::acted_on(run.state(), made))
}

impl<L: Layout> Copies<L> {
    /// Puts `count` copies of the ability whose entry is `original` on the stack. Where a layout
    /// lets one entry stand for them all, those that keep their targets are one entry, and past
    /// [`TARGETED_BATCH_CAP`] none is asked for new ones.
    pub(super) fn make_abilities(
        &self,
        run: &mut Run<'_, '_, L>,
        original: &StackEntry<L>,
        modes: ModePicks,
        shares: &Shares<L>,
        count: u64,
    ) -> Result<(), Stop> {
        let asks = self.new_targets && !original.targets.is_empty();
        let watched = triggers_apart(run.game().table, original, count);
        let together = L::Batch::SUPPORTED
            && run.game().table.batches()
            && !watched
            && (!asks || count > TARGETED_BATCH_CAP);
        if together {
            return self.put_abilities(run, original, modes, shares, count, false);
        }
        for _ in 0..count {
            self.put_abilities(run, original, modes, shares, 1, asks)?;
        }
        Ok(())
    }

    /// Puts one entry of `count` copies of the ability `original` on the stack, first asking for
    /// new targets if `asks`.
    ///
    /// CR 707.10: "A copy of a spell or ability copies both the characteristics of the spell
    /// or ability and all decisions made for it, including modes, targets, the value of X,
    /// and additional or alternative costs." An ability keeps its source and the information
    /// it triggered on. Putting the copy directly on the stack never triggers it again.
    pub(super) fn put_abilities(
        &self,
        run: &mut Run<'_, '_, L>,
        original: &StackEntry<L>,
        modes: ModePicks,
        shares: &Shares<L>,
        count: u64,
        asks: bool,
    ) -> Result<(), Stop> {
        let (game, resolution) = run.resolving();
        let mut copy = original.clone();
        if !hand_to(&mut copy, self.controller) {
            return Ok(());
        }
        // A copy of an ability is put on the stack, not activated, so no mana was spent on it.
        if game
            .table
            .can_either(Capability::MarksMana, Capability::ColorsSpent)
            && matches!(copy.item, StackItem::Activated { .. })
            && (copy.ability_in(game.table))
                .is_some_and(vellum_card::Ability::reads_activation_mana)
        {
            copy.forget_activation_spent();
        }
        if game
            .table
            .can_either(Capability::SpentOnX, Capability::ReadsActivationLife)
            && (copy.ability_in(game.table))
                .is_some_and(vellum_card::Ability::notes_activation_amounts)
        {
            copy.forget_spent_on_x();
        }
        // What happened before the copy was made did not happen since it was put on the stack.
        copy.modes = copy.modes.without_until_happened();
        copy.batch = L::Batch::ONE;
        if L::Batch::SUPPORTED && count > 1 {
            copy.batch = L::Batch::of(count, original.batch.per_member())
                .expect("a batch of copies has one or more");
        }
        if asks {
            retarget_copy(
                game,
                resolution,
                self.controller,
                &mut copy,
                None,
                modes,
                None,
                0,
            )?;
        }
        game.state
            .put_on_stack_with_words(game.sink, copy, Some(original.words))?;
        game.state.keep_stack_shares(shares.clone())?;
        if game.table.listens_anywhere().hears(EventKind::Targeted) {
            casting::top_targeted(game.state, game.table)?;
        }
        if asks {
            self.note_chosen(run, original)?;
        }
        Ok(())
    }

    /// Matches "whenever a player chooses one or more targets" for the copy of `original` just put
    /// on the stack, if new targets were chosen for it.
    pub(super) fn note_chosen(
        &self,
        run: &mut Run<'_, '_, L>,
        original: &StackEntry<L>,
    ) -> Result<(), Stop> {
        let game = run.game();
        if self.new_targets && game.table.can(Capability::WatchesStack) {
            casting::copy_chosen(game.state, game.table, original, self.controller)?;
        }
        Ok(())
    }
}
