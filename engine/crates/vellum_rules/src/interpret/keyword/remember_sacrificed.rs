//! "Each player sacrifices X creatures. This creature enters with two +1/+1 counters on it for each
//! creature sacrificed this way": what a spell keeps of what its own ability sacrificed.
//!
//! Implements: none. Keeps a number that the entering rules read as the spell resolves.

use vellum_card::{Amount, Objects};

use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// [`KeywordEffect::RememberSacrificedOnSpell`](vellum_card::KeywordEffect::RememberSacrificedOnSpell):
/// the spell whose ability is resolving remembers how many permanents the instruction before
/// sacrificed, however many it was told to. A copy of the ability adds what it sacrificed too, since
/// it is about the same spell. A spell that has left the stack is another object by now
/// (see [CR 400.7]): "An object that moves from one zone to another becomes a new object with no
/// memory of, or relation to, its previous existence." So nothing remembers the number.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let count = run.scene().amount(Amount::Count(&Objects::Sacrificed))?;
    let spell = (run.scene().subject.of.source)
        .filter(|&spell| run.state().is_current(spell))
        .filter(|spell| run.state().object(spell.slot).zone() == crate::state::Zone::Stack);
    if let Some(spell) = spell {
        run.game().state.count_sacrificed_for(spell.slot, count)?;
    }
    Ok(Outcome::NOTHING)
}
