//! What happens to unspent mana as a step or phase ends (see [CR 500.5]): "Then any unspent mana
//! left in a player's mana pool empties." Mana that firebending adds stays until end of combat,
//! and a rule change on a player ([`vellum_card::PlayerRules::unspent_mana`]) may keep their
//! mana or replace losing it.
//!
//! Implements: none. The turn module declares CR 500.5.
//!
//! [CR 500.5]: https://yawgatog.com/resources/magic-rules/#R5005

use crate::continuous::{layers, rule_change};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{State, TurnStep};
use crate::table::{Capability, GameTable};

/// Whether a player keeps the mana they don't lose until end of combat as `step` ends: a step
/// of the combat phase but its last, the end of combat step.
///
/// See [CR 106.4]: "Each player's mana pool empties at the end of each step and phase, and the
/// player is said to lose this mana." See [CR 702.189a]: "Until end of combat, you don't lose
/// this mana as steps and phases end."
///
/// [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064
/// [CR 702.189a]: https://yawgatog.com/resources/magic-rules/#R702189a
#[inline]
pub(super) fn keeps_combat_mana(step: TurnStep) -> bool {
    matches!(
        step,
        TurnStep::BeginningOfCombat
            | TurnStep::DeclareAttackers
            | TurnStep::DeclareBlockers
            | TurnStep::FirstStrikeDamage
            | TurnStep::CombatDamage
    )
}

/// Empties each player's mana pool as a step or phase ends. With `keep_until_end_of_combat`,
/// mana that lasts until end of combat stays ([`keeps_combat_mana`]).
#[inline]
pub(super) fn empty_pools<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    keep_until_end_of_combat: bool,
) -> Result<(), Full> {
    if t.can(Capability::KeepsUnspentMana) {
        return empty_under_rules(s, t, sink, keep_until_end_of_combat);
    }
    s.empty_mana_pools(keep_until_end_of_combat);
    Ok(())
}

/// [`empty_pools`] in a game with a card that keeps unspent mana or makes it another color. The
/// rule changes in force are read before any mana is lost, as a replacement effect must exist
/// before the event it replaces (see [CR 614.4]): "Replacement effects must exist before the
/// appropriate event occurs".
///
/// [CR 614.4]: https://yawgatog.com/resources/magic-rules/#R6144
#[cold]
#[inline(never)]
fn empty_under_rules<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    keep_until_end_of_combat: bool,
) -> Result<(), Full> {
    layers::refresh(s, t, sink)?;
    let mut rules = [vellum_card::UnspentMana::default(); crate::ids::Seat::ALL.len()];
    for player in s.players().in_seat_order() {
        rules[player.index()] = rule_change::unspent_mana(s, t, player);
    }
    s.empty_mana_pools_under(keep_until_end_of_combat, |player| rules[player.index()])
}
