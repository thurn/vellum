//! The special actions a player with priority may take, and whether anything they may do then is
//! worth stopping them for. Also opens the scope of an action of theirs ([`act`]).
//!
//! Implements: none. Each special action's own module declares its rule.

use crate::decision::{Candidates, Choice, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::{cancel_delayed, companion, end_effect, ignoring, paid_action, plot_top};
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::objects::{face_down, room};
use crate::replacement::event::{Cause, Sink, StackIx};
use crate::state::{Pending, State};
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
    end_effect::options(s, t, player, out)?;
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
/// Neither is a sacrifice to ignore a ban when the player couldn't then do what the ban stops
/// ([`ignoring::frees_nothing_now`]).
/// An action that prevents damage is one only while such damage is on the way.
pub(super) fn only_idle<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> bool {
    let floats = s.profile().floats_for(d.player);
    let quiet = s.profile().quiet_pointless.contains(d.player);
    if d.kind != DecisionKind::Priority || !(floats || quiet) {
        return false;
    }
    let idle = match &d.candidates {
        Candidates::Options(list) => list.iter().all(|o| match *o {
            Opt::Pass => true,
            Opt::Mana { .. } | Opt::PayLifeForMana { .. } => floats,
            // A standalone mana ability offered as `Opt::Activate` beside `Opt::Mana`:
            // a source's sacrifice alternative, or a mana-priced / multi-term mana ability.
            Opt::Activate { slot, ability }
                if floats
                    && mana::is_standalone_activate(s, t, slot, ability)
                    // No payment makes the mana of one that costs a sacrifice too, so what it
                    // could pay for isn't among the options.
                    && !mana::costs_a_sacrifice_too(s, t, slot, ability) =>
            {
                true
            }
            Opt::Activate { slot, ability } => {
                quiet
                    && (casting::pointless(s, t, slot, ability)
                        || ignoring::frees_nothing_now(s, t, d.player, slot, ability))
            }
            Opt::CancelDelayed(at) => quiet && !paid_action::worth_stopping_for(s, t, at),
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
            | Opt::EndEffect(_)
            | Opt::Companion => false,
        }),
        Candidates::Objects(_) | Candidates::Catalog(_) | Candidates::NumberRange(_) => false,
    };
    idle && !lands_of_others_help(s, t, d)
}

/// Whether tapping a land that the player of `d` doesn't control, which it offers, may let them cast
/// a spell that they lack the mana for. No cast that priority offers counts that mana, so without
/// this the priority would pass as one with nothing to do.
#[inline]
fn lands_of_others_help<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> bool {
    mana::may_borrow(t) && {
        let offers = (0..d.len()).any(|i| {
            let i = u16::try_from(i).expect("an option's index");
            matches!(
                d.candidates.option(Choice(i)),
                Some(Opt::Mana { slot, .. } | Opt::Activate { slot, .. })
                    if mana::may_tap_for_mana(s, t, d.player, slot)
            )
        });
        offers && casting::lacks_only_mana(s, t, d.player)
    }
}

/// Opens the scope of `player`'s own action, which answering the open decision with `option`
/// is: until the caller closes it, the events come from that player, but for those of the
/// mana abilities' effects, which open scopes of their own.
///
/// A player's own action is taking a special action
/// (see [CR 116.1](https://yawgatog.com/resources/magic-rules/#R1161): "Special actions are
/// actions a player may take when they have priority that don't use the stack."), activating
/// a mana ability, or any step of casting a spell, activating an ability
/// (see [CR 602.2b](https://yawgatog.com/resources/magic-rules/#R6022b): "The remainder of the
/// process for activating an ability is identical to the process for casting a spell listed
/// in rules 601.2b-i.") or putting a triggered ability on the stack
/// (see [CR 603.3b](https://yawgatog.com/resources/magic-rules/#R6033b): "each player, in APNAP
/// order, puts each triggered ability they control ... on the stack in any order they
/// choose"), which names that spell or ability: the top of the stack once it is there, the
/// place above the top as it is put there.
///
/// Every other answer is the game's and opens no scope: passing priority resolves the top of
/// the stack or ends the step, declaring attackers and blockers and dealing combat damage are
/// turn-based actions
/// (see [CR 703.1](https://yawgatog.com/resources/magic-rules/#R7031): "Turn-based actions are
/// game actions that happen automatically when certain steps or phases begin, or when each
/// step and phase ends."), as is the cleanup step's discard, the legend rule is a
/// state-based action, and the mulligans are the game's procedure for starting (see CR 103).
///
/// No resolution is under way while a decision is carried out as a player's action, so a
/// place on the stack is the state's index there ([`StackIx`]).
#[inline]
pub(super) fn act<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    option: Option<Opt<L>>,
) {
    sink.enter(|_| {
        // List index of the top stack entry; saturating at 0 is only used when the stack is empty.
        let top = StackIx::at(s.stack().len().saturating_sub(1));
        let next = StackIx::at(s.stack().len());
        let entry = match (s.pending(), option) {
            (Pending::Casting(_), _) => Some(top),
            (_, Some(Opt::Cast { .. } | Opt::Activate { .. } | Opt::Trigger(_))) => Some(next),
            _ => None,
        };
        // An opponent who chooses a target or a mode does not cast the spell: what follows is its
        // caster's.
        let player = if let Pending::Casting(c) = s.pending()
            && matches!(
                c.step,
                crate::state::CastStep::OpponentTarget(_) | crate::state::CastStep::OpponentMode(_)
            ) {
            c.player
        } else {
            player
        };
        Cause::Player { player, entry }
    });
}
