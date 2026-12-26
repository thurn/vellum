//! The player an entering permanent's own ability has it enter under
//! ([`Rewrite::EntersUnderChosenOpponent`]).
//!
//! Implements: none. Asks the choice of a replacement whose rules the parent module applies.

use vellum_card::ChosenKind;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::query::Copiable;

use super::super::Move;
use super::{choose, entering_player, kept_entering};
use crate::card::{Ability, AbilityIx, Replaced, Rewrite};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// "This enchantment enters under the control of an opponent of your choice": the player the
/// object of `proposal` would enter under chooses one of their opponents, and it enters under
/// that player's control instead. It is chosen before anything reads who will control the
/// permanent, such as "permanents your opponents control enter tapped" (see [CR 616.1b]): "If any
/// of the replacement and/or prevention effects would modify under whose control an object would
/// enter the battlefield, one of them must be chosen." A permanent that enters as a copy of
/// `copied` has the ability only if what it copies does. A player with one opponent is not asked,
/// and one with none keeps the permanent.
///
/// [CR 616.1b]: https://yawgatog.com/resources/magic-rules/#R6161b
pub(super) fn under_chosen_opponent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &mut Move<L>,
    copied: Option<Copiable<L>>,
) -> Result<(), Full> {
    let (slot, entry) = (proposal.slot, proposal.entry);
    let Some(ability) = kept_entering(s, t, slot, entry, copied, gives_control)? else {
        return Ok(());
    };
    crate::coverage::hit(ability);
    let chooser = entering_player(s, slot, entry.controller);
    let chosen = choose::player(s, sink, slot, chooser, ChosenKind::Opponent)?;
    if let Some(ChosenValue::Player(opponent)) = chosen {
        proposal.entry.controller = Some(opponent);
    }
    Ok(())
}

/// The ability of `face` that has its permanent enter under a chosen opponent, with its index.
fn gives_control(face: &crate::card::Face) -> Option<(AbilityIx, &'static Ability)> {
    (0u8..).zip(face.abilities).find_map(|(n, ability)| {
        let r = ability.replacement()?;
        (r.replaces == Replaced::ThisEnters && r.rewrite == Rewrite::EntersUnderChosenOpponent)
            .then_some((AbilityIx::new(n), ability))
    })
}
