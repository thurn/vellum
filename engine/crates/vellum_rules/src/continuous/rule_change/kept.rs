//! The permanents that can't be enchanted and those that some players can't gain control of, as
//! "Noncreature artifacts you control can't be enchanted, and other players can't gain control of
//! them." says.
//!
//! Implements: none. Reads prohibitions (see CR 101.2) on attaching Auras and on gaining control.

use vellum_card::{Governed, Objects};
use vellum_kernel::filter::is_for;
use vellum_kernel::reference::Permanents;

use super::makers;
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether no Aura can become attached to the permanent in `slot`, whoever controls the Aura
/// ([`Governed::BecomeEnchanted`], see CR 303.4). It says nothing of an Aura that is attached. One
/// test while no card of the game says it.
#[inline]
pub(crate) fn cant_be_enchanted<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !t.rules_of(RuleKind::CantBeEnchanted).is_empty()
        && said_of(s, t, RuleKind::CantBeEnchanted, slot, None)
}

/// Whether `player` can't gain control of the permanent in `slot` ([`Governed::GainControl`]). See
/// CR 101.2: "the "can't" effect takes precedence." One test while no card of the game says it.
#[inline]
pub(crate) fn cant_gain_control<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> bool {
    !t.rules_of(RuleKind::CantGainControl).is_empty()
        && said_of(s, t, RuleKind::CantGainControl, slot, Some(player))
}

/// Those of `permanents` that `player` can gain control of ([`cant_gain_control`]), settled before an
/// effect gives any: the permanent that says so may be among them.
#[inline]
pub(crate) fn obtainable<L: Layout>(
    game: &mut Game<'_, L>,
    permanents: Permanents<L>,
    player: Seat,
) -> Result<Permanents<L>, Full> {
    if game.table.rules_of(RuleKind::CantGainControl).is_empty() {
        return Ok(permanents);
    }
    layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (&*game.state, game.table);
    Ok(permanents.filter(|slot| !cant_gain_control(s, t, slot, player)))
}

/// Whether a permanent makes a rule change of `kind` about the permanent in `slot`, one for `player`
/// if there is one. The filter is read for the maker's controller, through the words of its text.
#[cold]
#[inline(never)]
fn said_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: RuleKind,
    slot: L::Slot,
    player: Option<Seat>,
) -> bool {
    s.object(slot).on_battlefield()
        && makers(s, t, kind).any(|(maker, id, you)| {
            let rule = t.rule(id);
            let (Governed::BecomeEnchanted(Objects::All { filter, .. })
            | Governed::GainControl(Objects::All { filter, .. })) = rule.what
            else {
                unreachable!("a ban on enchanting or on gaining control of permanents");
            };
            player.is_none_or(|player| is_for(&rule.players, player, you))
                && filter.matches(s, t, slot, you, &s.words_of(maker))
        })
}
