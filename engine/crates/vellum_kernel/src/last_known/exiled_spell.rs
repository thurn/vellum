//! The choices made for a spell that an effect exiles to put it back on the stack later, kept
//! while its card stays in exile: "exiles it ... puts it onto the stack as a copy of the original
//! spell" ([`RememberedSpell`]).
//!
//! Implements: none. The parent module keeps what is known of departed objects.

use super::DepartedSpell;
use crate::effects::{Continuous, MoveReplacement};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::memos::{Link, Memo, ObjectMarks};
use crate::object::ObjectRef;
use crate::query::Copiable;
use crate::reference::Spell;
use crate::stack::{Shares, StackItem};
use crate::state::{Duration, StackEntry, State, Zone};
use crate::table::GameTable;

/// A spell as it was on the stack, with every choice made for it (see [CR 707.10]): "A copy of a
/// spell or ability copies both the characteristics of the spell or ability and all decisions made
/// for it, including modes, targets, the value of X, and additional or alternative costs."
///
/// The record is a row of [`State::departed_spells`] whose object is the card in exile, and the
/// memos that say what was chosen and paid ([`Memo::is_choice_of_spell`]), which that card has. So
/// it ends as the card leaves exile, and a card exiled again has none (see CR 400.7).
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
pub struct RememberedSpell<L: Layout> {
    /// Its stack entry: its targets, X, costs paid, face and controller.
    pub entry: StackEntry<L>,
    /// What a copy of it is.
    pub copiable: Copiable<L>,
    /// How its targets divide what it deals or puts.
    pub shares: Shares<L>,
    /// Whether it is exiled whenever it leaves the stack, as a paid flashback cost says.
    exiled_as_it_leaves: bool,
    choices: Vec<Memo<L>>,
}

impl<L: Layout> State<L> {
    /// What to remember of `spell`, on the stack, before an effect exiles it. A target that is an
    /// ability is gone already: that ability has left the stack by the time the card returns,
    /// and another could be in its place (see CR 608.2b).
    #[cold]
    #[inline(never)]
    pub fn spell_to_remember(&self, spell: Spell<L>) -> Option<RememberedSpell<L>> {
        let place = self.spell_stack_position(spell.slot())?;
        let mut entry = self.stack()[place].clone();
        for target in entry.targets.as_mut_slice() {
            if let Some(crate::state::AbilityTarget::At(ability)) = target.as_ability() {
                *target = target.after_removal(ability);
            }
        }
        let mut choices: Vec<_> = (self.memos(spell.slot()).iter())
            .filter(|memo| memo.is_choice_of_spell())
            .collect();
        // Each creature that convoked it, as the card remembers one that has left: a creature's
        // own memo ends with the turn.
        let convoked = Memo::Convoked(Link::to(spell.into()));
        choices.extend(
            (self.memos.entries.iter())
                .filter(|e| e.memo == convoked)
                .map(|e| Memo::ConvokerLeft(Link::to(self.object_ref(e.slot)))),
        );
        Some(RememberedSpell {
            entry,
            copiable: self.copiable(spell.slot()),
            shares: self.stack_shares(place),
            exiled_as_it_leaves: (self.move_replacements(spell.into())).any(|r| {
                matches!(
                    r,
                    MoveReplacement::Flashback | MoveReplacement::ExileInsteadOfLeaving
                )
            }),
            choices,
        })
    }

    /// Keeps `remembered` of the spell that `card`, now in exile, was, for as long as the card
    /// stays there.
    ///
    /// # Errors
    ///
    /// [`Full`] if the table of departed spells or the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn keep_exiled_spell(
        &mut self,
        card: ObjectRef<L>,
        remembered: RememberedSpell<L>,
    ) -> Result<(), Full> {
        let RememberedSpell {
            mut entry,
            copiable,
            shares,
            exiled_as_it_leaves,
            choices,
        } = remembered;
        if let Some(spell) = entry.spell() {
            // See CR 607.2q: cards exiled to pay its cost are exiled with what it becomes.
            self.repoint_exiled_with(spell, card);
        }
        if let StackItem::Spell { object, .. } = &mut entry.item {
            *object = card;
        }
        self.departed_spells.push(DepartedSpell {
            entry,
            copiable,
            damage_shares: shares,
            ..DepartedSpell::default()
        })?;
        for memo in choices {
            self.remember(card.slot, memo)?;
        }
        if exiled_as_it_leaves {
            self.mark(card.slot, ObjectMarks::EXILED_LEAVING_STACK)?;
        }
        Ok(())
    }

    /// What is remembered of the spell that `card` was ([`State::keep_exiled_spell`]), if it is
    /// still the same card in exile.
    #[cold]
    #[inline(never)]
    pub fn exiled_spell(&self, card: ObjectRef<L>) -> Option<RememberedSpell<L>> {
        let row = self
            .departed_spell(card)
            .filter(|row| self.waits_in_exile(row))?;
        Some(RememberedSpell {
            entry: row.entry.clone(),
            copiable: row.copiable,
            shares: row.damage_shares.clone(),
            exiled_as_it_leaves: (self.marks(card.slot))
                .contains(ObjectMarks::EXILED_LEAVING_STACK),
            choices: (self.memos(card.slot).iter())
                .filter(|memo| memo.is_choice_of_spell())
                .collect(),
        })
    }

    /// Makes the card just put on the stack the spell that `remembered` says, a copy of
    /// the original (see CR 707.10), controlled by `controller`, and returns its stack entry, for the
    /// rules to put on the stack. `card` is what it was in exile.
    ///
    /// Where the card is not what the original spell was, as when that was cast face down, a copy
    /// effect says what it is (see [CR 707.2]): "When copying an object, the copy acquires the
    /// copiable values of the original object’s characteristics". The effect goes on with the
    /// permanent the spell becomes, and ends as that object moves anywhere else.
    ///
    /// # Errors
    ///
    /// [`Full`] if a store has no room.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    #[cold]
    #[inline(never)]
    pub fn become_remembered_spell(
        &mut self,
        t: &GameTable,
        card: ObjectRef<L>,
        controller: Seat,
        remembered: RememberedSpell<L>,
    ) -> Result<(StackEntry<L>, Shares<L>), Full> {
        let RememberedSpell {
            mut entry,
            copiable,
            shares,
            exiled_as_it_leaves,
            choices,
        } = remembered;
        let slot = card.slot;
        let object = self.object_ref(slot);
        let spell = self.spell(object).expect("a card just put on the stack");
        let values = copiable.recorded(t);
        let (_, face) = values.record(t);
        self.become_spell(spell, face, controller);
        if self.copiable(slot) != values {
            let source = self.object(slot).card;
            let copy = Continuous::Copy(object, values);
            self.start_effect(source, copy, Duration::Indefinite)?;
        }
        if exiled_as_it_leaves {
            // The cost paid is part of what is copied, and so is its rider (see CR 702.34a).
            let goes = Continuous::Move(object, MoveReplacement::Flashback);
            self.start_effect(values.card(), goes, Duration::Indefinite)?;
        }
        for memo in choices {
            if let Memo::ConvokerLeft(link) = memo
                && link == Link::to(self.object_ref(link.slot))
            {
                self.remember(link.slot, Memo::Convoked(Link::to(object)))?;
            } else {
                self.remember(slot, memo)?;
            }
        }
        self.repoint_exiled_with(card, object);
        if let StackItem::Spell {
            object: named,
            controller: by,
            card,
            face: up,
            ..
        } = &mut entry.item
        {
            (*named, *by, *card, *up) = (object, controller, values.card(), face);
        }
        Ok((entry, shares))
    }

    /// Whether `row` is of a card that waits in exile to go back on the stack
    /// ([`State::keep_exiled_spell`]). Any other spell's object is no longer current.
    pub(super) fn waits_in_exile(&self, row: &DepartedSpell<L>) -> bool {
        (row.entry.spell()).is_some_and(|card| {
            self.is_current(card) && self.object(card.slot).zone() == Zone::Exile
        })
    }
}
