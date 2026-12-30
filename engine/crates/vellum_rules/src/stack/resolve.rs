//! Resolving the top of the stack (see CR 608), and transactional replay for bodies that pause
//! (architecture §7.3).
//!
//! [CR 405.5](https://yawgatog.com/resources/magic-rules/#R4055): "When all players pass in
//! succession, the top (last-added) spell or ability on the stack resolves."
//!
//! An ability that may ask a question ([`Ability::asks`]) runs on the scratch copy of the
//! state with the answers recorded so far. If it finishes, the copy becomes the state. If it
//! asks a question the record cannot answer, the copy is discarded and the question waits in
//! `pending` with the record, over the unchanged pre-resolution state; the answer is appended
//! and it runs again from the start. An inline answer source runs every body once on the
//! state itself.
//!
//! Implements: CR 608.2b, CR 608.2m, CR 608.2n, CR 608.3, CR 702.102d, CR 702.109

use crate::bitboard::Bitboard;
use vellum_card::definition::Shape;

use crate::PlayerSet;
use crate::card::{Ability, CastingKind, CastingOption, Face, FaceIx, Stop};
use crate::casting;
use crate::chance;
use crate::continuous::layers;
use crate::decision::{Answers, Choice, Decision, Outcome, StallReason};
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::keyword::paradigm;
use crate::layout::{Layout, Queue};
use crate::observation::Observation;
use crate::replacement::event::{self, Entry, Event, Reason, Sink, Tagged};
use crate::resolution::Resolution;
use crate::scratch::Scratch;
use crate::stack::{batch, epic, trigger};
use crate::state::{MoveReplacement, Pending, Shares, StackEntry, State, TargetPlaces, Zone};
use crate::table::{Capability, GameTable};
use crate::{interpret, replacement};
use vellum_kernel::memos::Memo;
use vellum_kernel::stacks::TriggerBatch as _;

mod bestow;
mod cast_for;
mod cast_memories;
mod controlled;
mod designations;
pub(crate) mod immediate;
mod legality;
pub(crate) mod restarted;
mod sole_target;

pub(super) use legality::condition_fails;
pub use legality::legal_targets;

/// Resolves the top of the stack, or continues a paused resolution with its record.
///
/// While a replacement effect's choice can come up ([`replacement::may_ask`]), as a dredge for a
/// card the body draws, every body runs on the copy, since any may meet it. In a game with a
/// card that chooses a value as it enters, so does a body that may put a permanent onto the
/// battlefield, and a permanent spell that makes such a choice itself
/// ([`replacement::resolution_may_ask`]). An inline source
/// then answers each question as the run stops at it, and the body runs again with the
/// answer recorded: the record holds a replacement's choice and the body's own questions in
/// the order they came, so each run asks them alike.
///
/// A resolution that finishes with no choice made since the state was last the same is a
/// loop of mandatory actions, and the game is a draw
/// (see [CR 104.4b](https://yawgatog.com/resources/magic-rules/#R1044b)): "If a game ...
/// somehow enters a "loop" of mandatory actions, repeating a sequence of events with no way
/// to stop, the game is a draw." [`State::note_resolution`] finds it.
pub(crate) fn resolve<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
) -> Result<(), Full> {
    // Whether a player who passed on this trigger passes on the next entry unasked
    // (`Profile::passes_identical_triggers`) is settled while both are on the stack. The
    // active player receives priority after it resolves
    // (see [CR 117.3b](https://yawgatog.com/resources/magic-rules/#R1173b)), and is asked again
    // unless the next entry is the same trigger again.
    let yielded = s.any_yielded();
    let stack_before = s.stack().len();
    let top_batched = L::Batch::SUPPORTED
        && s.stack()
            .last()
            .is_some_and(|entry| entry.batch.count() > 1);
    let again_beneath = yielded
        && match s.stack() {
            [.., beneath, top] => trigger::same_trigger_again(s, t, top, beneath),
            _ => false,
        };
    resolve_top(s, t, x, a)?;
    if yielded {
        let same_top_remains = top_batched && s.stack().len() >= stack_before;
        s.note_resolving(same_top_remains || again_beneath);
    }
    if !matches!(s.pending(), Pending::Resolving(_) | Pending::Mulligans)
        && (!State::<L>::SUPPORTS_SUBGAMES || s.turn().number() != 0)
        && s.outcome().is_none()
        && s.note_resolution()
    {
        crate::sba::reveal_face_down(s, &mut x.events);
        s.end_game(Outcome::Draw);
    }
    Ok(())
}

/// [`resolve`] up to the loop check.
#[inline]
fn resolve_top<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
) -> Result<(), Full> {
    let entry = s.stack().last().expect("a stack entry to resolve");
    let ability = entry.ability_in(t);
    let (record, random) = match s.pending() {
        Pending::Resolving(r) => (r.record.clone(), r.random),
        Pending::None
        | Pending::PlayOrDraw { .. }
        | Pending::Mulligans
        | Pending::Discard(_)
        | Pending::LegendRule { .. }
        | Pending::EnterPayingLife { .. }
        | Pending::DeclareAttackers { .. }
        | Pending::DeclareBlockers { .. }
        | Pending::CombatDamage { .. }
        | Pending::ExactCombatDamage(_)
        | Pending::Casting(_)
        | Pending::StepActions(_)
        | Pending::TurnStart(_)
        | Pending::ReplacingLoss(_)
        | Pending::Returning(_)
        | Pending::TurningFaceUp { .. }
        | Pending::OrderEntered { .. }
        | Pending::EnterChoosing { .. }
        | Pending::EnterPaying { .. }
        | Pending::EnterCopying { .. }
        | Pending::ManaAction(_)
        | Pending::ManaColor { .. }
        | Pending::Outlet { .. }
        | Pending::ManaType(_)
        | Pending::ManaPrice { .. }
        | Pending::Companion { .. }
        | Pending::CommanderColor { .. }
        | Pending::CompanionPayment { .. }
        | Pending::CancelDelayedPayment { .. }
        | Pending::EndEffectPayment { .. }
        | Pending::UnlockingDoor { .. }
        | Pending::PlottingTop { .. }
        | Pending::PayingToAttack { .. }
        | Pending::PayingPartsToAttack { .. }
        | Pending::PayingPartsToBlock { .. }
        | Pending::ColorForLife(_)
        | Pending::PayingToBlock { .. }
        | Pending::AgreeToBlock { .. }
        | Pending::AgreeToAttack
        | Pending::ArrangePiles { .. }
        | Pending::CommandZone { .. }
        | Pending::Exert { .. }
        | Pending::Enlist { .. }
        | Pending::KeepTapped { .. }
        | Pending::LimitUntap { .. }
        | Pending::UntapOfType { .. }
        | Pending::ReplaceDestruction { .. }
        | Pending::ChooseSector { .. }
        | Pending::ChooseProtector { .. } => (Default::default(), 0),
    };
    let may_ask = replacement::resolution_may_ask(s, t, entry, ability);
    // The source is asked first: whether an ability written as data asks is read from its
    // effect, which a rollout's inline source never needs.
    let may_play_subgame =
        State::<L>::SUPPORTS_SUBGAMES && ability.is_some_and(Ability::starts_subgame);
    if L::Batch::SUPPORTED
        && entry.batch.is_batched()
        && !may_play_subgame
        && !ability.is_some_and(Ability::asks)
        && record.is_empty()
    {
        let (spell, controller) = (entry.spell(), entry.controller());
        let payment = rewind(s, &mut x.events);
        // The copies of a spell that resolve as one batch each cause what they do.
        x.events.resolving_spell = spell;
        x.events.resolving_for = Some(controller);
        let outcome = batch::try_resolve(s, t, &mut x.events, ability, may_ask);
        x.events.resolving_spell = None;
        x.events.resolving_for = None;
        unwind(s, &mut x.events, payment);
        if matches!(outcome?, batch::BatchOutcome::Resolved) {
            return Ok(());
        }
    }
    if !may_ask && !may_play_subgame && (a.inline() || !ability.is_some_and(Ability::asks)) {
        // An inline source runs the body once on the committed state. A resolution that
        // paused under another source, as search's tree nodes do before a rollout takes over,
        // replays its record first, from what was known as it began.
        let payment = rewind(s, &mut x.events);
        let paused = run(
            s,
            t,
            &mut x.events,
            Some(a),
            Run {
                record: record.as_slice(),
                random,
                open: false,
            },
            ability,
        );
        unwind(s, &mut x.events, payment);
        let paused = paused?;
        debug_assert!(
            paused.is_none() || s.outcome().is_some(),
            "a body paused outside a scratch copy"
        );
        return Ok(());
    }
    resolve_on_copy(s, t, x, a, ability, record, random)
}

/// [`resolve`] on the scratch copy: for a body that may ask while its source pauses, and for
/// every body while a replacement effect's choice can come up.
#[inline(never)]
fn resolve_on_copy<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    ability: Option<&'static Ability>,
    mut record: L::Queue<L::Index, 32>,
    mut random: u32,
) -> Result<(), Full> {
    let inline = a.inline();
    // The body runs on the state itself, with the scratch copy kept to go back to: a run
    // that finishes stays as it is, so it costs one copy of the state, and a run that
    // stops at a question or fails is undone from the copy (§7.3).
    let (mut spare, mut sink) = x.copy_to_spare(s);
    loop {
        let payment = rewind(s, sink);
        // Events of a run that ends paused are discarded with it.
        let mark = sink.len();
        let answers = (!inline).then_some(&mut *a as &mut dyn Answers<L>);
        let open = Run {
            record: record.as_slice(),
            random,
            open: true,
        };
        let paused = run(s, t, sink, answers, open, ability);
        unwind(s, sink, payment);
        // The record goes on with the random outcomes the run met before its question, for
        // the next run to replay (`State::pause_resolution`).
        (record, random) = sink.asking.take_record();
        let question = match paused {
            Ok(None) => return Ok(()),
            Ok(Some(question)) => question,
            Err(full) => {
                sink.truncate(mark);
                s.clone_from(spare);
                return Err(full);
            }
        };
        sink.truncate(mark);
        let hidden = sink.asking.take_hidden();
        // Only an instruction that plays a subgame pauses with an engine-only question.
        if State::<L>::SUPPORTS_SUBGAMES && question.is_empty() {
            std::mem::swap(s, spare);
            return crate::game::subgame::enter(s, spare, t, sink, (record, random), question);
        }
        if inline {
            // The answer is counted on the copy, which holds the committed state while the state
            // itself holds the position at the question.
            let answer = answer_inline(spare, &mut Game::new(s, t, sink), a, &question);
            (spare, sink) = x.copy_back(s);
            match answer? {
                Some(c) => crate::resolution::record_choice(&question, c, hidden, |word| {
                    record.push(word)
                })?,
                None => return Ok(()),
            }
            continue;
        }
        // The state goes back to the copy, with what the run showed the players. Nothing reads
        // the position at the question from here on, so it is overwritten, which costs one copy
        // where exchanging the two costs five.
        keep_what_was_seen(spare, s, chance::replaying(sink));
        s.clone_from(spare);
        // While the question is open no one holds priority; the finished resolution gives
        // it to the active player (see CR 117.3b).
        s.reset_passes();
        s.pause_resolution(record, random, sink.asking.random_slots(), question, hidden);
        s.keep_secret_answers(sink.asking.secret_answers());
        return Ok(());
    }
}

/// An inline source's answer to `question`, which a run on the copy `paused` stopped at, as
/// the index to record, counted toward the committed state `s`'s budget as a decision `next`
/// returned would be. `None` once the budget is spent: the game is then over, stalled.
pub(crate) fn answer_inline<L: Layout>(
    s: &mut State<L>,
    paused: &mut Game<'_, L>,
    a: &mut dyn Answers<L>,
    question: &Decision<L>,
) -> Result<Option<Choice>, Full> {
    if s.decisions_spent() {
        s.end_game(Outcome::Stalled(StallReason::DecisionsPerTurn));
        return Ok(None);
    }
    // Show the same updated characteristics as a replay to this question.
    layers::refresh(paused.state, paused.table, paused.sink)?;
    let paused = paused.state();
    s.count_decision();
    if question.len() > 1 {
        s.note_choice();
    }
    // A body builds its questions for the player each belongs to; the player controlling
    // them answers (see CR 724.5, `engine::controlled`).
    let c = if paused.turn().has_controller() || s.turn().has_controller() {
        let decider = if paused.turn().has_controller() {
            paused.decider(question.player)
        } else {
            s.decider(question.decider)
        };
        if decider == question.decider {
            a.answer(Observation::paused(paused, s, decider), question)
        } else {
            let mut asked = question.clone();
            asked.decider = decider;
            a.answer(Observation::paused(paused, s, decider), &asked)
        }
    } else {
        a.answer(Observation::paused(paused, s, question.decider), question)
    };
    debug_assert!(c.is_some(), "an inline answer source declined to answer");
    Ok(Some(c.unwrap_or(Choice(0))))
}

/// `a`'s answer to `question`, asked of the player controlling its player this turn.
#[cold]
#[inline(never)]
pub(crate) fn answer_controlled<L: Layout>(
    s: &State<L>,
    paused: &State<L>,
    a: &mut dyn Answers<L>,
    question: &Decision<L>,
) -> Option<Choice> {
    let asked = crate::engine::controlled(s, question.clone());
    a.answer(Observation::paused(paused, s, asked.decider), &asked)
}

/// The answers a [`run`] starts from, and whether a question past them stops it
/// ([`crate::asking`]).
#[derive(Clone, Copy)]
struct Run<'a, L: Layout> {
    record: &'a [L::Index],
    /// The entries of `record` that hold random outcomes ([`crate::state::Resolving`],
    /// "Random outcomes").
    random: u32,
    open: bool,
}

/// Readies `s`, the committed state or a copy of it, to run a body from its start: with no
/// question open, with what players knew as the resolution began, which a paused resolution
/// keeps ([`State::resume_resolution`]), and with the cards its earlier runs revealed beyond
/// that in the sink, so chance does not count them as revealed again ([`chance`]). The
/// caller [`unwind`]s the sink once the run returns.
fn rewind<L: Layout>(s: &mut State<L>, sink: &mut Sink<L>) -> PlayerSet {
    let payment = s.profile().asks_payment;
    if let Pending::Resolving(r) = s.pending()
        && r.asks_payment != payment
    {
        let mut profile = s.profile();
        profile.asks_payment = r.asks_payment;
        s.set_profile(profile);
    }
    sink.revealed = s.resume_resolution();
    payment
}

/// Leaves the sink as it was before a run [`rewind`] readied it for: forgets the cards the
/// earlier runs revealed, and closes the scope [`run`] opened.
fn unwind<L: Layout>(s: &mut State<L>, sink: &mut Sink<L>, payment: PlayerSet) {
    if s.profile().asks_payment != payment {
        let mut profile = s.profile();
        profile.asks_payment = payment;
        s.set_profile(profile);
    }
    sink.revealed = Bitboard::EMPTY;
    sink.leave();
}

/// What a paused run showed a player stays known in the committed state (architecture
/// §13): the cards a body looked at, revealed or drew before its question. A player who
/// looked at the top of their library knows those cards while they decide, so a state
/// determinized from what they know replays the body to the same question.
///
/// The runs themselves start from what was known as the resolution began
/// ([`State::resume_resolution`]). A card a run showed after one of its questions, as a discarded
/// card shown to the opponent, would otherwise be known before that question in the next run,
/// so the question would be asked with other candidates and its recorded index would name
/// another answer.
///
/// A slot keeps its identity through the moves of a run, so a card seen there is the card the
/// committed state holds in that slot, unless something random dealt identities anew (a
/// shuffle, a random order); then only a slot that is still the same object counts. A card
/// picked at random deals none: every run picks the same one ([`crate::state::Resolving`],
/// "Random outcomes").
///
/// A run that replayed a save's record (`settled`) may have bound recorded cards to the slots
/// it revealed, trading identities among the cards no player knew ([`chance`]). With nothing
/// random dealt since, the committed state takes those identities, still unknown to every
/// player there, so the cards seen are the cards it holds and the run replays to the same
/// question.
pub(crate) fn keep_what_was_seen<L: Layout>(s: &mut State<L>, run: &State<L>, settled: bool) {
    if settled && run.rng().shuffle == s.rng().shuffle {
        chance::adopt_unknown(s, run);
    }
    s.keep_seen(run);
}

/// Replays a paused resolution into the scratch state up to its question, so a viewer sees
/// the position the question is asked in (§7.3): the cards Brainstorm drew, for example. Its
/// events go to `seen` with their tags if given, and are not kept otherwise.
pub(crate) fn replay_to_question<'a, L: Layout>(
    s: &State<L>,
    t: &GameTable,
    x: &'a mut Scratch<L>,
    seen: Option<&mut Vec<Tagged<L>>>,
    resolving: Option<&mut Option<(usize, StackEntry<L>)>>,
) -> Result<&'a State<L>, Full> {
    let Pending::Resolving(r) = s.pending().clone() else {
        unreachable!("a paused resolution");
    };
    let entry = s.stack().last().expect("a stack entry to resolve");
    let ability = entry.ability_in(t);
    let (spare, sink) = x.copy_to_spare(s);
    let payment = rewind(spare, sink);
    let mark = sink.len();
    let open = Run {
        record: r.record.as_slice(),
        random: r.random,
        open: true,
    };
    let paused = run_answered(spare, t, sink, None, open, ability, resolving);
    unwind(spare, sink, payment);
    // Discard per-question flags set during the preview replay so they do not leak into the
    // next `next` call sharing this scratch.
    let _ = sink.asking.take_hidden();
    let _ = sink.asking.take_enter_as_copy();
    // The question may be asked before the engine's loop refreshes the layers, and a viewer reads
    // characteristics and rules from this position.
    if let Err(full) = paused.and_then(|_| layers::refresh(spare, t, sink)) {
        sink.truncate(mark);
        return Err(full);
    }
    match seen {
        Some(seen) => seen.extend(sink.take_from(mark)),
        None => sink.truncate(mark),
    }
    Ok(spare)
}

/// Resolves the top of `s`'s stack, answering from `answered`'s record and then
/// `answers`. Returns the question it paused at, if it did: one its body asked, or a
/// replacement effect's choice somewhere below it, which stops the run from any depth
/// ([`crate::asking`]).
///
/// Everything it does is the resolving spell's or ability's doing, down to its leaving the
/// stack ([`Cause::Effect`](crate::replacement::event::Cause::Effect)). It opens the sink's scope as it
/// takes the entry off the stack and returns with it open, however it ends: the caller
/// closes it ([`unwind`]), so that the question comes back through no frame of its own.
///
/// A run with no answers recorded that cannot stop, as nearly every resolution of a game is,
/// leaves the sink's record as it is between runs, closed and empty.
fn run<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    answers: Option<&mut dyn Answers<L>>,
    answered: Run<'_, L>,
    ability: Option<&'static Ability>,
) -> Result<Option<Decision<L>>, Full> {
    if answered.open || !answered.record.is_empty() {
        return run_answered(s, t, sink, answers, answered, ability, None);
    }
    let (entry, shares, popped) = batch::pop_or_peel(s, t, sink, ability)?;
    sink.enter_resolution(|| s.stack().len() - usize::from(!popped));
    controlled::body(s, t, sink, answers, entry, ability, shares, popped)
}

/// [`run`] with a record to answer from or a question to stop at.
#[inline(never)]
fn run_answered<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    answers: Option<&mut dyn Answers<L>>,
    answered: Run<'_, L>,
    ability: Option<&'static Ability>,
    resolving: Option<&mut Option<(usize, StackEntry<L>)>>,
) -> Result<Option<Decision<L>>, Full> {
    sink.asking
        .begin_replaying(answered.record, answered.random, answered.open)?;
    let (entry, shares, popped) = batch::pop_or_peel(s, t, sink, ability)?;
    let place = s.stack().len() - usize::from(!popped);
    if let Some(resolving) = resolving {
        *resolving = Some((place, entry.clone()));
    }
    sink.enter_resolution(|| place);
    let scopes = sink.save_scopes();
    let ran = controlled::body(s, t, sink, answers, entry, ability, shares, popped);
    let stopped = sink.asking.end();
    match ran {
        Err(full) => {
            sink.restore_scopes(scopes);
            // Values and copies chosen for permanents of a batch that stopped before they
            // moved.
            sink.chosen.clear();
            sink.looked = None;
            sink.copies.clear();
            sink.copied_counters.clear();
            sink.exiled_by.clear();
            sink.returned_later.clear();
            sink.exiled_instead_by.clear();
            sink.put_by = None;
            sink.entered_once.clear();
            sink.exiled.clear();
            sink.chosen_secretly.clear();
            sink.chosen_permanents.clear();
            sink.emblems.clear();
            stopped.map_or(Err(full), |question| Ok(Some(question)))
        }
        ran => ran,
    }
}

/// The body of [`run`], once the entry is off the stack.
#[allow(
    clippy::disallowed_methods,
    clippy::too_many_arguments,
    reason = "reads the face of the resolving spell; carries popped flag for batched fallback"
)]
fn body<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut answers: Option<&mut dyn Answers<L>>,
    mut entry: StackEntry<L>,
    ability: Option<&'static Ability>,
    shares: Shares<L>,
    popped: bool,
) -> Result<Option<Decision<L>>, Full> {
    let def = t.def(entry.card());
    // CR 702.102d: "the controller of the spell follows the instructions of the
    // left half and then follows the instructions of the right half." A fused entry's
    // combined spell ability already puts the instructions in that order.
    let face = def.face(entry.face());
    // CR 608.2b: "If all its targets, for every instance of the word "target," are now
    // illegal, the spell or ability doesn't resolve." One that chose no targets is not
    // targeted (see CR 115.6) and resolves.
    let legal = ability.map_or(TargetPlaces::default(), |ability| {
        legal_targets(s, t, &entry, ability)
    });
    let spell = entry.spell();
    let paradigm_copiable = paradigm::copiable(s, t, spell);
    let mutating = spell.is_some() && mutating(face, &entry);
    if mutating && legal.is_empty() {
        // see CR 702.140b: "As a mutating creature spell begins resolving, if its target is
        // illegal, it ceases to be a mutating creature spell and continues resolving as a
        // creature spell and will be put onto the battlefield under the control of the spell's
        // controller."
        paradigm::note_resolved(s, t, entry.controller(), paradigm_copiable)?;
        enter_battlefield(s, t, sink, &entry)?;
    } else if ability.is_some() && !entry.targets.is_empty() && legal.is_empty() {
        if spell.is_some() && face.is_bestowed() {
            paradigm::note_resolved(s, t, entry.controller(), paradigm_copiable)?;
            bestow::resolve_as_creature(s, t, sink, &entry)?;
        } else if spell.is_some() {
            casting::leave_stack(s, t, sink, &entry, Zone::Graveyard, Reason::Resolve)?;
        }
    } else if spell.is_some() && !face.is_instant_or_sorcery() && !mutating {
        // An Aura's spell ability, which says what it targets, does its work by entering.
        if let Some(ability) = ability {
            crate::coverage::hit(ability);
        }
        paradigm::note_resolved(s, t, entry.controller(), paradigm_copiable)?;
        enter_battlefield(s, t, sink, &entry)?;
    } else if ability.is_some_and(|b| condition_fails(s, t, &entry, b)) {
        // Removed from the stack; it does nothing.
    } else {
        if t.can_either(Capability::Ascend, Capability::DesignatedAbilities) {
            designations::before_instructions(s, t, sink, &entry, face, ability)?;
        }
        if t.can(Capability::ReadsSoleTargets) && face.is_instant_or_sorcery() {
            sole_target::remember(s, &entry)?;
        }
        if let Some(ability) = ability {
            // See CR 608.2c: "The controller of the spell or ability follows its instructions
            // in the order written." Count this resolution only after the checks above.
            if t.can(Capability::CountsResolutions) && ability.counts_resolutions() {
                s.count_resolution(&mut entry)?;
            }
            let answers = answers.as_mut().map(|a| &mut **a as &mut dyn Answers<L>);
            let mut resolution = Resolution::new(entry, ability, legal, answers);
            resolution.damage_shares = shares;
            let mut game = Game::new(s, t, sink);
            crate::coverage::hit(ability);
            let flow = interpret::resolve(&mut game, &mut resolution);
            let question = resolution.question.take();
            let paused = interpret::finish(&mut game, flow)?;
            // See CR 725.1: this process differs "from the normal process for resolving
            // spells and abilities." The turn-ending instruction has handled the stack and
            // started cleanup. One that ends combat has begun the next phase (see CR 725.2). Commit the run without normal resolution's timing or moves.
            // See CR 728.1: "A game that is restarted immediately ends."
            if matches!(
                flow,
                Err(Stop::EndTurn | Stop::EndCombatPhase | Stop::RestartGame)
            ) || game.state.outcome().is_some()
            {
                return Ok(None);
            }
            if paused {
                return Ok(question);
            }
            if t.can(Capability::Epic) {
                epic::begin(&mut game, &resolution)?;
            }
            if t.can(Capability::Paradigm) {
                paradigm::after_spell(&mut game, &resolution, paradigm_copiable)?;
            }
            if t.listens_anywhere().hears(event::EventKind::Acted) {
                trigger::act_resolved(game.state, t, &resolution.entry, ability)?;
            }
            if t.listens_anywhere()
                .hears(event::EventKind::FinalSagaChapter)
            {
                trigger::final_saga_chapter_resolved(game.state, t, &resolution.entry, ability)?;
            }
            finish_spell(game.state, t, game.sink, &resolution.entry, def.shape)?;
        } else {
            paradigm::note_resolved(s, t, entry.controller(), paradigm_copiable)?;
            finish_spell(s, t, sink, &entry, def.shape)?;
        }
    }
    if spell.is_none() {
        sink.note(Event::AbilityFinished);
    }
    // The entry leaves the stack last, whatever became of a spell's card: one its own effect
    // moved resolved on without it
    // ([CR 608.2m](https://yawgatog.com/resources/magic-rules/#R6082m): "If an instant spell,
    // sorcery spell, or ability that can legally resolve leaves the stack once it starts to
    // resolve, it will continue to resolve fully.").
    if popped {
        sink.resolved();
        s.settle_captured_words();
    }
    // see CR 117.3b: "The active player receives priority after a spell or ability (other than a
    // mana ability) resolves."
    s.give_priority(s.turn().active());
    Ok(None)
}

/// CR 608.2n: "As the final part of an instant or sorcery spell's resolution, the spell
/// is put into its owner's graveyard." A spell that moved itself, as Time Spiral does, has
/// already left the stack.
#[inline]
pub(super) fn finish_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    shape: Shape,
) -> Result<(), Full> {
    if let Some(spell) = entry.spell().and_then(|spell| s.spell(spell)) {
        if entry.face() == FaceIx::BACK && matches!(shape, Shape::Adventure | Shape::Omen) {
            return casting::finish_inset(s, t, sink, entry, spell, shape);
        }
        let slot = spell.slot();
        casting::finish_resolving(s, t, sink, entry)?;
        if t.can(Capability::Haunts) {
            queue_spell_haunt(s, t, slot, entry)?;
        }
    }
    Ok(())
}

/// Queues the haunt triggered ability of an instant or sorcery spell that just landed in a
/// graveyard during its resolution (see CR 702.55a). Does nothing for a spell copy, a spell
/// sent elsewhere (such as exiled by flashback or rebound), or a face without `Ability::haunt_spell`.
/// The trigger belongs to the card's owner because a card in a graveyard has no controller
/// (see CR 113.8).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a graveyard has the printed abilities of the face that resolved"
)]
fn queue_spell_haunt<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: &StackEntry<L>,
) -> Result<(), Full> {
    if s.object(slot).zone() != Zone::Graveyard || s.object(slot).is_token() {
        return Ok(());
    }
    let Some(owner) = s.object(slot).owner() else {
        return Ok(());
    };
    let (card, face) = (entry.card(), entry.face());
    let abilities = t.def(card).face(face).abilities;
    for (index, ability) in abilities.iter().enumerate() {
        if ability.is_haunt_spell()
            && let Ok(index) = u8::try_from(index)
        {
            s.queue_trigger(crate::state::PendingTrigger {
                of: crate::state::AbilityRef {
                    source: Some(s.object_ref(slot)),
                    card,
                    face,
                    ability: crate::state::TriggeredAbility::own(crate::card::AbilityIx::new(
                        index,
                    )),
                    controller: owner.into(),
                },
                info: crate::state::TriggerInfo::default(),
                words: None,
                batch: Default::default(),
            })?;
        }
    }
    Ok(())
}

/// Whether `entry`, a spell of the face `face`, is a mutating creature spell: one cast for
/// its mutate cost (see [CR 702.140a]): "If you do, it becomes a mutating creature spell". Its
/// spell ability merges it with its target as it resolves ([`vellum_card::Effect::Mutate`]).
///
/// [CR 702.140a]: https://yawgatog.com/resources/magic-rules/#R702140a
pub(super) fn mutating<L: Layout>(face: &Face, entry: &StackEntry<L>) -> bool {
    !entry.costs().is_empty()
        && (entry.costs().listed(face)).any(|o| matches!(o, CastingOption::Mutate { .. }))
}

/// A permanent spell resolves, entering with what it was cast with: kicked, its offspring
/// cost or impending cost paid, and X.
///
/// [CR 608.3a](https://yawgatog.com/resources/magic-rules/#R6083a): "If the object that's
/// resolving has no targets, it becomes a permanent and enters the battlefield under the
/// control of the spell's controller." [CR 608.3c](https://yawgatog.com/resources/magic-rules/#R6083c):
/// "If the object that's resolving is an Aura spell, it becomes a permanent and is put onto the
/// battlefield under the control of the spell's controller attached to the player or object it
/// was targeting." see [CR 712.10](https://yawgatog.com/resources/magic-rules/#R71210): "a
/// resolving double-faced spell that becomes a permanent is put onto the battlefield with the
/// same face up that was face up on the stack."
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the resolving spell"
)]
pub(super) fn enter_battlefield<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
) -> Result<(), Full> {
    let spell = entry.spell().expect("a spell's card");
    let face = t.def(entry.card()).face(entry.face());
    let mut how = Entry {
        controller: Some(entry.controller()),
        face: entry.face(),
        x: entry.x,
        // An Aura spell's target; a mutating creature spell entering as a creature attaches
        // to nothing.
        attach: if mutating(face, entry) {
            None
        } else {
            entry.targets.as_slice().first().and_then(|target| {
                use vellum_kernel::Attachment;
                target
                    .as_object()
                    .map(|r| Attachment::Object(r.slot))
                    .or_else(|| target.as_player().map(Attachment::Player))
            })
        },
        ..Entry::default()
    };
    if !entry.costs().is_empty() {
        how.paid = entry.costs().kinds(face, t.keyed_grants());
        let copied = s.object(spell.slot).is_token();
        cast_for::counters(entry, face, t.keyed_grants(), copied, &mut how)?;
    }
    if entry.paid().is_some() {
        how.returned = crate::interpret::returned_mana_value(s, t, entry)?;
    }
    if t.can(Capability::ManaSpent) {
        crate::casting::carry_mana_spent(s, t, spell.slot, entry.card(), entry.face(), &mut how);
    }
    if t.can(Capability::MarksMana) {
        how.spent_from = casting::mana_sources(s, t, spell.slot, entry.card(), entry.face());
    }
    how.kicked = casting::times_kicked(s, t, spell.slot);
    if t.can(Capability::ReadsConvokers) {
        how.convoked = s.convoked_by(spell.slot);
    }
    if t.can(Capability::ReadsEmergeToughness) {
        how.emerge_toughness = s.emerge_toughness(spell.slot);
    }
    if t.can(Capability::PaysWithObjects) {
        how.delved = s.delved_keywords(spell.slot);
    }
    if t.can(Capability::ReadsChosen) {
        how.chosen_type = s.chosen_of(spell.slot, vellum_card::ChosenKind::CreatureType);
    }
    let gift = casting::gift::promised(s, t, spell.slot);
    // Read while it is still the spell, for the permanent to remember.
    let first_cast = (t.tallies().ranks_casts())
        .then(|| s.first_cast_kinds(spell.slot))
        .flatten();
    // Who cast it, whoever controls it now: read before the move, which ends the memo.
    let caster = s.spell_taken_from(spell.slot).unwrap_or(entry.controller());
    if t.can(Capability::SneakWindow) && how.paid.contains(CastingKind::Sneak) {
        crate::zones::sneak_entry(s, spell, entry.controller(), &mut how);
    }
    // Cast under a permission that says it enters tapped (see CR 614.1c), read while it is still
    // the spell. With no replacement live on any object, one AND.
    how.tapped |= (s.move_replacements(spell)).any(|r| r == MoveReplacement::EntersTapped);
    let entered = Bitboard::single(spell.slot);
    event::put_batch(
        s,
        t,
        sink,
        entry.controller(),
        entered,
        Reason::Resolve,
        how,
    )?;
    if how.attacking.is_some() {
        crate::zones::leave_noncreatures(&mut Game::new(s, t, sink), entered)?;
    }
    if s.has_damage_effects()
        && let Some(permanent) = s.permanent_at(spell.slot)
    {
        s.carry_spell_shields(spell, permanent);
    }
    if t.can_either(
        Capability::ReadsConvokers,
        Capability::CastResolutionTriggers,
    ) || t.can(Capability::PaysWithObjects)
    {
        cast_memories::settle(s, t, sink, face, entry)?;
    }
    if let Some(opponent) = gift {
        casting::gift::remember(s, spell.slot, opponent)?;
    }
    if let Some(kinds) = first_cast
        && let Some(permanent) = s.permanent_at(spell.slot)
    {
        s.remember(permanent.slot(), Memo::FirstCast(caster, kinds))?;
    }
    Ok(())
}
