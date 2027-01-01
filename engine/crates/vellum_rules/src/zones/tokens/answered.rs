//! One token off its stack for each answer of a player that names one.
//!
//! In a `Large` state, identical tokens share a slot. A player who picks such a slot picks one of
//! its tokens, so that token gets a slot of its own before any rule reads the answer. An answer is
//! read in one of two ways, and both come here:
//!
//! - A decision of the game, or a step of a cast or an activation that a resolution makes
//!   ([`in_decision`]). The state is left at the question, and the answer is carried out from there.
//! - A question that a resolution or a replacement effect asks as it runs ([`option`] and
//!   [`object`]). The run's record keeps the index of the answer, so a later run takes the token off
//!   again.
//!
//! The stack stays a candidate as long as it holds a token, so a player told to choose two may
//! choose two of one stack.
//!
//! What players choose in secret is the exception to the second way: those tokens leave their stacks
//! once they are revealed (`interpret::run::choices::secret`), as a stack that parted sooner would
//! tell the other players what was chosen.
//!
//! Implements: none. The rules that ask each question are declared by the modules that ask it.

use vellum_card::{DecisionKind, Shape};
use vellum_kernel::event::Sink;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::stack::split_one;
use crate::bitboard::Bitboard;
use crate::decision::{Candidates, Choice, Decision, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{Pending, State};

/// The object that `option`, an answer to a question of `kind`, has the rules act on, which is
/// one token where its slot holds several. None where the option names no object, or names a whole
/// stack.
fn acted_on<L: Layout>(kind: DecisionKind, option: Opt<L>) -> Option<L::Slot> {
    // Whether an option to attack names an attacker that is declared already, and is being put in a
    // band. It may be a whole stack, declared with `Opt::AttackAll`.
    let is_declared = match kind {
        DecisionKind::AttackTarget => true,
        DecisionKind::Priority
        | DecisionKind::PlayOrDraw
        | DecisionKind::KeepOrMulligan
        | DecisionKind::TriggerOrder
        | DecisionKind::Attacker
        | DecisionKind::Blocker
        | DecisionKind::BlockTarget
        | DecisionKind::DamageDivision
        | DecisionKind::X
        | DecisionKind::TargetCount
        | DecisionKind::Target
        | DecisionKind::PaymentPlan
        | DecisionKind::ManaPayment
        | DecisionKind::CastOffer
        | DecisionKind::YesNo
        | DecisionKind::ChooseObject
        | DecisionKind::ChooseUpTo
        | DecisionKind::Mode => false,
    };
    match option {
        Opt::Attack { slot, .. } => (!is_declared).then_some(slot),
        Opt::Defender(slot) => slot,
        Opt::Block(slot)
        | Opt::Lethal(slot)
        | Opt::Object(slot)
        | Opt::PlayLand(slot)
        | Opt::TurnFaceUp(slot)
        | Opt::PlotTop(slot)
        | Opt::Cast { slot, .. }
        | Opt::Activate { slot, .. }
        | Opt::Mana { slot, .. }
        | Opt::ConvokeHybrid { slot, .. }
        | Opt::Unlock { slot, .. }
        | Opt::Lock { slot, .. }
        | Opt::PlayLandFace { slot, .. } => Some(slot),
        // It declares every token of the stack as an attacker.
        Opt::AttackAll(_)
        // The rest name no object.
        | Opt::Pass
        | Opt::Play
        | Opt::Draw
        | Opt::Keep
        | Opt::Mulligan
        | Opt::Trigger(_)
        | Opt::Yes
        | Opt::No
        | Opt::Done
        | Opt::Pool(_)
        | Opt::Number(_)
        | Opt::Plan(_)
        | Opt::Player(_)
        | Opt::Ability(_)
        | Opt::Companion
        | Opt::FreeMulligan
        | Opt::AttackPlayer(_)
        | Opt::CancelDelayed(_)
        | Opt::EndEffect(_)
        | Opt::PayLifeForMana { .. } => None,
    }
}

/// `option`, which names the object in `from`, naming the one in `to` instead.
fn renamed<L: Layout>(option: Opt<L>, from: L::Slot, to: L::Slot) -> Opt<L> {
    match option {
        // A creature that starts a band names itself as its first member.
        Opt::Attack { band, .. } => Opt::Attack {
            slot: to,
            band: band.map(|first| if first == from { to } else { first }),
        },
        Opt::Defender(_) => Opt::Defender(Some(to)),
        Opt::Block(_) => Opt::Block(to),
        Opt::Lethal(_) => Opt::Lethal(to),
        Opt::Object(_) => Opt::Object(to),
        Opt::TurnFaceUp(_) => Opt::TurnFaceUp(to),
        Opt::Activate { ability, .. } => Opt::Activate { slot: to, ability },
        Opt::Mana { color, .. } => Opt::Mana { slot: to, color },
        Opt::ConvokeHybrid { pair, .. } => Opt::ConvokeHybrid { slot: to, pair },
        Opt::Unlock { door, .. } => Opt::Unlock { slot: to, door },
        Opt::Lock { door, .. } => Opt::Lock { slot: to, door },
        Opt::PlayLand(_)
        | Opt::PlayLandFace { .. }
        | Opt::PlotTop(_)
        | Opt::Cast { .. }
        | Opt::AttackAll(_)
        | Opt::Pass
        | Opt::Play
        | Opt::Draw
        | Opt::Keep
        | Opt::Mulligan
        | Opt::Trigger(_)
        | Opt::Yes
        | Opt::No
        | Opt::Done
        | Opt::Pool(_)
        | Opt::Number(_)
        | Opt::Plan(_)
        | Opt::Player(_)
        | Opt::Ability(_)
        | Opt::Companion
        | Opt::FreeMulligan
        | Opt::AttackPlayer(_)
        | Opt::CancelDelayed(_)
        | Opt::EndEffect(_)
        | Opt::PayLifeForMana { .. } => unreachable!("{option:?} names no token of a stack"),
    }
}

/// `option`, chosen for a question of `kind`, naming one token where it named a stack.
#[inline]
pub(crate) fn one_of<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    kind: DecisionKind,
    option: Opt<L>,
) -> Result<Opt<L>, Full> {
    if !L::Multiplicity::SUPPORTED || !s.has_stacks() {
        return Ok(option);
    }
    let Some(slot) = acted_on(kind, option).filter(|&slot| s.multiplicity(slot) > 1) else {
        return Ok(option);
    };
    let one = split_one(s, sink, slot)?;
    Ok(renamed(option, slot, one))
}

/// The option that the answer `c` to `d` takes, among a question's options, naming one token where
/// it named a stack. For a question asked as something resolves or is replaced.
#[inline]
pub(crate) fn option<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    d: &Decision<L>,
    c: Choice,
) -> Result<Opt<L>, Full> {
    let option = (d.candidates.option(c)).expect("an answer among the options");
    one_of(s, sink, d.kind, option)
}

/// The object that the answer `c` to `d` picks, one token of a stack, or none where it picks none.
/// For a question asked as something resolves or is replaced.
///
/// A throw names a place to aim, and no token to act on, so it takes none off its stack.
#[inline]
pub(crate) fn object<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    d: &Decision<L>,
    c: Choice,
) -> Result<Option<L::Slot>, Full> {
    let picked = (d.candidates.object(c)).or_else(|| crate::resolution::picked(d, c));
    let Some(slot) = picked else {
        return Ok(None);
    };
    if d.prompt.shape() == Shape::Throw {
        return Ok(Some(slot));
    }
    split_one(s, sink, slot).map(Some)
}

/// The decision `d` and its answer `c`, with one token in the place of the stack that the answer
/// names, or none where it names no stack.
///
/// A question of a paused run ([`crate::state::Pending::paused`]) is not one of these: its answer is
/// recorded as it is, and the run takes the token off ([`option`], [`object`]). Nor is one that puts
/// permanents that entered together in order: the tokens of a stack are alike, so they are put in
/// order together.
#[inline]
pub(crate) fn in_decision<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    d: &Decision<L>,
    c: Choice,
) -> Result<Option<(Decision<L>, Choice)>, Full> {
    if !L::Multiplicity::SUPPORTED
        || !s.has_stacks()
        || s.pending().paused().is_some()
        || matches!(s.pending(), Pending::OrderEntered { .. })
    {
        return Ok(None);
    }
    parted(s, sink, d, c)
}

/// [`in_decision`], for a question whose answer may take a token off a stack.
#[cold]
#[inline(never)]
fn parted<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    d: &Decision<L>,
    c: Choice,
) -> Result<Option<(Decision<L>, Choice)>, Full> {
    let chosen = (d.candidates.object(c).map(Opt::Object)).or_else(|| d.candidates.option(c));
    let Some(chosen) = chosen else {
        return Ok(None);
    };
    let one = one_of(s, sink, d.kind, chosen)?;
    if one == chosen {
        return Ok(None);
    }
    let mut d = d.clone();
    if let (Candidates::Objects(_), Opt::Object(slot)) = (&d.candidates, one) {
        d.candidates = Candidates::Objects(Bitboard::single(slot));
        return Ok(Some((d, Choice(0))));
    }
    let mut options: L::Queue<Opt<L>, { crate::decision::OPTIONS }> = Default::default();
    for option in d.candidates.options() {
        options.push(if option == chosen { one } else { option })?;
    }
    d.candidates = Candidates::Options(options);
    Ok(Some((d, c)))
}
