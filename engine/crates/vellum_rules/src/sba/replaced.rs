//! The choice of a permanent's controller among several effects that would replace its
//! state-based destruction, as umbra armor of two Auras on a creature with lethal damage (see
//! [CR 616.1]): "the affected object's controller (or its owner if it has no controller) or the
//! affected player chooses one to apply". State-based actions run on the state itself, where no
//! question can stop them, so the choices are asked before any action is performed
//! ([`Pending::ReplaceDestruction`]), and the check runs once they are all answered.
//!
//! Implements: none. Asks the choices of CR 616.1 for the destructions of CR 704.5g.
//!
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161

use super::{check_with, destroyed_for_damage};
use crate::bitboard::Bitboard;
use crate::card::Keywords;
use crate::decision::{Decision, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::{self, event::Sink};
use crate::state::{Pending, SavedBy, State};
use crate::table::GameTable;

/// The creatures with lethal damage, or damage from a source with deathtouch, that are not
/// indestructible: those a check would destroy.
pub(super) fn lethal<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let destructible = (s.permanents_with_derived())
        .filter(|(_, d)| !d.keywords.contains(Keywords::INDESTRUCTIBLE))
        .map(|(slot, _)| slot)
        .collect();
    destroyed_for_damage(s, t, destructible)
}

/// Opens the first choice `chosen` does not answer, if there is one, and returns whether it did.
/// Only a game with an effect that replaces a destruction comes here.
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    chosen: &[(L::Slot, SavedBy<L>)],
) -> Result<bool, Full> {
    let lethal = lethal(s, t);
    let asks = replacement::unresolved_destruction(s, t, lethal, chosen)?.is_some();
    if asks {
        let mut answers = <L::Queue<_, 8>>::default();
        for &each in chosen {
            answers.push(each)?;
        }
        s.ask(Pending::ReplaceDestruction { chosen: answers });
    }
    Ok(asks)
}

/// The open choice of [`Pending::ReplaceDestruction`].
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    chosen: &[(L::Slot, SavedBy<L>)],
) -> Result<Decision<L>, Full> {
    let open = replacement::unresolved_destruction(s, t, lethal(s, t), chosen)?;
    Ok(open
        .expect("a destruction with several replacements")
        .decision)
}

/// Answers the open choice with `option`: the object whose effect applies, the player whom the
/// regeneration shield that applies keeps, or [`Opt::Done`] for a regeneration that nothing is named
/// for.
/// The next choice opens, or the state-based actions are performed.
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    chosen: &[(L::Slot, SavedBy<L>)],
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let open = replacement::unresolved_destruction(s, t, lethal(s, t), chosen)?;
    let slot = open.expect("a destruction with several replacements").slot;
    let by = replacement::named(option.unwrap_or(Opt::Done));
    let chosen = [chosen, &[(slot, by)]].concat();
    s.settle_question();
    check_with(s, t, sink, &chosen).map(|_| ())
}
