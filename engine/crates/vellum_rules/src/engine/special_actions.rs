//! The special actions a player with priority may take, and whether anything they may do then is
//! worth stopping them for.
//!
//! Implements: none. Each special action's own module declares its rule.

use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::{cancel_delayed, companion, ignoring, plot_top};
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::objects::{face_down, room};
use crate::state::State;
use crate::table::GameTable;
use crate::{casting, mana};

/// Appends to `player`'s priority options the special actions that are no activated ability
/// (see [CR 117.1c](https://yawgatog.com/resources/magic-rules/#R1171c)): "A player may take some
/// special actions any time they have priority."
#[inline]
pub(super) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    face_down::face_up_options(s, t, player, out)?;
    companion::options(s, t, player, out)?;
    room::options(s, t, player, out)?;
    plot_top::options(s, t, player, out)?;
    ignoring::options(s, t, player, out)?;
    cancel_delayed::options(s, t, player, out)
}

/// Whether `d` is a priority decision whose only action is passing, but for activating mana
/// abilities on their own: the engine answers it as a lone pass where it would one, as floating
/// mana that nothing else can spend now changes nothing
/// (see [CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064): "Each player's mana pool
/// empties at the end of each step and phase").
///
/// So is a priority whose other actions are activations that would do nothing, for the player
/// offered them quietly ([`crate::profile::Profile::quiet_pointless`]): paying a cost for no effect is
/// legal (see [CR 602.2](https://yawgatog.com/resources/magic-rules/#R6022)), but no reason to stop.
pub(super) fn only_idle<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> bool {
    let floats = s.profile().floats_for(d.player);
    let quiet = s.profile().quiet_pointless.contains(d.player);
    if d.kind != DecisionKind::Priority || !(floats || quiet) {
        return false;
    }
    match &d.candidates {
        Candidates::Options(list) => list.iter().all(|o| match *o {
            Opt::Pass => true,
            Opt::Mana { .. } => floats,
            // A standalone mana ability offered as `Opt::Activate` beside `Opt::Mana`:
            // a source's sacrifice alternative, or a mana-priced / multi-term mana ability.
            Opt::Activate { slot, ability }
                if floats && mana::is_standalone_activate(s, t, slot, ability) =>
            {
                true
            }
            Opt::Activate { slot, ability } => quiet && casting::pointless(s, t, slot, ability),
            Opt::PlayLand(_)
            | Opt::PlayLandFace { .. }
            | Opt::Play
            | Opt::Draw
            | Opt::Keep
            | Opt::Mulligan
            | Opt::ConvokeHybrid { .. }
            | Opt::FreeMulligan
            | Opt::Trigger(_)
            | Opt::Yes
            | Opt::No
            | Opt::Done
            | Opt::Attack { .. }
            | Opt::AttackAll(_)
            | Opt::Defender(_)
            | Opt::AttackPlayer(_)
            | Opt::Block(_)
            | Opt::Lethal(_)
            | Opt::Cast { .. }
            | Opt::Pool(_)
            | Opt::Number(_)
            | Opt::Plan(_)
            | Opt::Player(_)
            | Opt::Ability(_)
            | Opt::Object(_)
            | Opt::TurnFaceUp(_)
            | Opt::Unlock { .. }
            | Opt::PlotTop(_)
            | Opt::Lock { .. }
            | Opt::CancelDelayed(_)
            | Opt::Companion => false,
        }),
        Candidates::Objects(_) | Candidates::Catalog(_) | Candidates::NumberRange(_) => false,
    }
}
