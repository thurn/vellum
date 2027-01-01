//! The divisions of combat damage asked in the same run as the damage is dealt in, while a shield or a
//! redirection of a limited amount is in force. Its player may be asked which of the damage it applies
//! to (see CR 615.7), and that question can only pause the run that the step's turn-based actions are,
//! which starts over once it is answered. A division that ended that run would leave the damage to be
//! dealt outside it, where nothing can be asked.
//!
//! Implements: none. Asks what its parent module assigns.

use super::{LethalAssignment, division_decision, next_division};
use crate::bitboard::Bitboard;
use crate::decision::Opt;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{Pending, State};
use crate::table::GameTable;
use crate::zones::tokens::answered;

/// Whether the divisions are asked in this run.
#[inline]
pub(super) fn divides<L: Layout>(s: &State<L>, sink: &Sink<L>) -> bool {
    s.limits_next_damage() && sink.asking.is_open()
}

/// Asks for the division of each source that has one and is not among `done`, and adds the creatures
/// picked to `lethal`. The state holds the open division as it does outside a run, for whoever shows
/// the question.
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut done: Bitboard<L::Slot>,
    lethal: &mut L::Queue<LethalAssignment<L>, 32>,
) -> Result<(), Full> {
    while let Some(source) = next_division(s, t, done) {
        s.ask(Pending::CombatDamage {
            source,
            done,
            lethal: lethal.clone(),
        });
        let question = division_decision(s, t, source, lethal.as_slice())?;
        let answer = crate::replacement::answer(s, sink, &question)?;
        if let Opt::Lethal(target) = answered::option(s, sink, &question, answer)? {
            lethal.push(LethalAssignment { source, target })?;
        } else {
            done.insert(source);
        }
        s.settle_question();
    }
    Ok(())
}
