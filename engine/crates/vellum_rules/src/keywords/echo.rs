//! Echo ([CR 702.30]): a triggered ability that makes a player pay for a permanent again at
//! the first upkeep after it came under their control.
//!
//! [CR 702.30]: https://yawgatog.com/resources/magic-rules/#R70230
//!
//! The ability is [`Ability::echo`], a triggered ability of its controller's upkeep whose
//! intervening "if" is [`Condition::EchoDue`]. That condition reads a mark,
//! [`ObjectMarks::ECHO_DUE`], which this module sets on a permanent with echo as it enters the
//! battlefield or changes control, and clears from the active player's permanents as their
//! upkeep ends. A permanent that came under its controller's control during their upkeep
//! keeps the mark for the next one. The mark is written only in a game with
//! [`Capability::Echo`], so no other game pays for it. Its effect, [`KeywordEffect::Echo`],
//! asks the controller whether to pay the ability's cost, with [`Purpose::UnlessPays`].
//!
//! Implements: CR 702.30
//!
//! [`Ability::echo`]: vellum_card::Ability::echo
//! [`Condition::EchoDue`]: vellum_card::Condition::EchoDue
//! [`KeywordEffect::Echo`]: vellum_card::KeywordEffect::Echo
//! [`Purpose::UnlessPays`]: vellum_card::Purpose::UnlessPays

use crate::replacement::event::EventKind;
use vellum_card::{Act, Effect, ManaCost, Objects, Players};
use vellum_kernel::Seat;
use vellum_kernel::memos::ObjectMarks;
use vellum_kernel::reference::Permanent;
use vellum_kernel::rule_changes::RuleKind;

use crate::bitboard::Bitboard;
use crate::card::{Flow, Stop};
use crate::casting::payment;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::stack::trigger;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// "If you don't, sacrifice it."
static SACRIFICE: Effect = Effect::Sacrifice(Objects::This);

/// [`KeywordEffect::Echo`](vellum_card::KeywordEffect::Echo) ([CR 702.30a]): "“Echo [cost]”
/// means “At the beginning of your upkeep, if this permanent came under your control since
/// the beginning of your last upkeep, sacrifice it unless you pay [cost].”" The cost is the
/// ability's own. A player who can't pay is not asked (see CR 118.3), and a permanent that
/// has left the battlefield is neither paid for nor sacrificed. A player who may pay {0} rather
/// than the echo cost ([`Governed::EchoCostZero`](vellum_card::Governed::EchoCostZero)) is asked
/// that first, and is asked for the echo cost itself after a no.
///
/// [CR 702.30a]: https://yawgatog.com/resources/magic-rules/#R70230a
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Flow {
    if run.permanents(Objects::This).slots().is_empty() {
        return run.carry_out_or_nothing(None);
    }
    let (cost, player) = {
        let resolution = run.resolution();
        (resolution.ability.cost(), resolution.controller())
    };
    let paid = if may_pay_zero(run, player)? {
        true
    } else if cost.parts().is_empty() {
        // The question is about the permanent the payment keeps.
        let about = run.scene().objects(Objects::This);
        let (game, resolution) = run.resolving();
        payment::may_pay(game, resolution, player, cost.mana, payment::UNLESS, about)?
    } else {
        payment::may_pay_instruction(run, Players::You, *cost)?.did
    };
    if paid {
        paid_echo(run, player)?;
    }
    run.carry_out_or_nothing((!paid).then_some(&SACRIFICE))
}

/// Whether `player` pays {0} rather than the echo cost of the permanent whose ability resolves: a
/// rule change lets them, they control the permanent, and they choose to. One load and a test in a
/// game with no card that says so.
fn may_pay_zero<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat) -> Result<bool, Stop> {
    let zero = run.game().table.rules_of(RuleKind::EchoCostZero);
    if zero.is_empty() || run.state().rules_for(player).common(zero).is_empty() {
        return Ok(false);
    }
    let about = run.scene().objects(Objects::This);
    if (about.sole()).is_none_or(|slot| run.state().controller(slot) != player) {
        return Ok(false);
    }
    let (game, resolution) = run.resolving();
    payment::may_pay(
        game,
        resolution,
        player,
        ManaCost::generic(0),
        payment::UNLESS,
        about,
    )
}

/// Tells the "when this creature's echo cost is paid" triggers of the permanent whose echo
/// `player` just paid. Only in a game with a card that listens for acts.
fn paid_echo<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat) -> Result<(), Full> {
    if !run
        .resolving()
        .0
        .table
        .listens_anywhere()
        .hears(EventKind::Acted)
    {
        return Ok(());
    }
    let permanents = run.permanents(Objects::This);
    let (game, _) = run.resolving();
    for slot in permanents.slots().sorted(|slot| slot) {
        let paid_for = game.state.object_ref(slot);
        trigger::permanent_acted(game.state, game.table, player, Act::PaysEcho, paid_for)?;
    }
    Ok(())
}

/// Marks `permanent`, which just entered the battlefield, as owing its echo cost if it has echo:
/// it has come under its controller's control (CR 702.30a). One test of the table in a game
/// without [`Capability::Echo`].
///
/// # Errors
///
/// If the permanent had no status and the memo store has no room.
#[inline]
pub(crate) fn entered<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    if t.can(Capability::Echo) {
        came_under_control(s, t, permanent)?;
    }
    Ok(())
}

/// Marks `permanent`, which just entered the battlefield or came under another player's
/// control, as owing its echo cost, if it has echo: it "came under your control since the
/// beginning of your last upkeep" (CR 702.30a). Called only in a game with
/// [`Capability::Echo`].
///
/// # Errors
///
/// If the permanent had no status and the memo store has no room.
#[cold]
#[inline(never)]
pub fn came_under_control<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    debug_assert!(t.can(Capability::Echo));
    let slot = permanent.slot();
    if has_echo(s, t, slot) {
        s.mark(slot, ObjectMarks::ECHO_DUE)?;
    }
    Ok(())
}

/// Whether the permanent in `slot` has an echo ability now.
#[allow(
    clippy::disallowed_methods,
    reason = "echo is printed on the face the permanent has, or in the text it took; no card grants it"
)]
fn has_echo<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    if let Some(text) = s.exchanged_text(slot) {
        return (text.merged_faces(t)).any(|(card, face)| {
            let abilities = t.def(card).face(face).abilities;
            abilities.iter().any(vellum_card::Ability::is_echo)
        });
    }
    let face = s.copiable(slot).face(t);
    face.abilities.iter().any(vellum_card::Ability::is_echo)
}

/// The control changes the state-based check found that a static ability made, read before
/// and after [`State::note_control_changes`]: each permanent with echo that it has just made
/// not continuously controlled came under its new controller's control now.
///
/// # Errors
///
/// If the memo store had no room.
#[cold]
#[inline(never)]
pub(crate) fn note_control_changes<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    let before: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).is_summoning_sick())
        .collect();
    s.note_control_changes()?;
    let mut i = 0;
    while i < s.battlefield().len() {
        let slot = s.battlefield()[i];
        if !before.contains(slot)
            && s.object(slot).is_summoning_sick()
            && let Some(permanent) = s.permanent_at(slot)
        {
            came_under_control(s, t, permanent)?;
        }
        i += 1;
    }
    Ok(())
}

/// Clears the echo marks of the active player's permanents as their upkeep ends: each one
/// that has been under their control continuously since the turn began came under their
/// control before this upkeep began, so it no longer came under their control "since the
/// beginning of your last upkeep" at the next one (CR 702.30a). A permanent that came under
/// their control during this upkeep keeps its mark. Called only in a game with
/// [`Capability::Echo`].
#[cold]
#[inline(never)]
pub(crate) fn upkeep_ends<L: Layout>(s: &mut State<L>) {
    let marked = s.marked(ObjectMarks::ECHO_DUE);
    if marked.is_empty() {
        return;
    }
    let active = s.turn().active();
    let mut i = 0;
    while i < s.battlefield().len() {
        let slot = s.battlefield()[i];
        if marked.contains(slot)
            && s.controller(slot) == active
            && !s.object(slot).is_summoning_sick()
        {
            s.unmark(slot, ObjectMarks::ECHO_DUE);
        }
        i += 1;
    }
}
