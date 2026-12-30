//! A paused resolution that starts over because a player left the game while its question was
//! open (see [CR 800.4a]).
//!
//! The record of a paused resolution holds indexes into the candidates of its questions, and
//! with a player's objects gone an index may name another answer, or none. So the answers are
//! read as what they chose before the player leaves ([`answers`]), and the resolution then
//! runs from its start and is given again each one whose question comes up again with that
//! choice among its candidates ([`resolve`]). It pauses at the first question that has none.
//!
//! Implements: none. Replays a resolution's answers when its candidates have changed.
//!
//! [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a

use super::{Run, rewind, run, unwind};
use crate::decision::{Answers, Candidates, Choice, Decision, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::resolution::{picked, record_choice};
use crate::scratch::Scratch;
use crate::state::{Pending, State, hidden_pick_of};
use crate::table::GameTable;

/// The questions of a paused resolution that were answered, in order, with what each answer
/// chose.
pub(crate) type Answered<L> = Vec<(Decision<L>, Opt<L>)>;

/// The answers the paused resolution was given so far, or none if no resolution is paused.
/// Runs the resolution up to each of its questions. A number chosen from a range, and an
/// option named by its place in a list that may change, are not read, nor any answer after
/// a number: the resolution asks again.
pub(crate) fn answers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
) -> Result<Answered<L>, Full> {
    let mut answers = Vec::new();
    // In a game of two, a player who leaves ends the game.
    if s.players().count() < 3 {
        return Ok(answers);
    }
    let Pending::Resolving(r) = s.pending() else {
        return Ok(answers);
    };
    let Some(ability) = s.stack().last().map(|entry| entry.ability_in(t)) else {
        return Ok(answers);
    };
    let record = r.record.as_slice();
    let mut known = 0;
    while known < record.len() {
        let (spare, sink) = x.copy_to_spare(s);
        let payment = rewind(spare, sink);
        let mark = sink.len();
        let open = Run {
            record: &record[..known],
            random: r.random,
            open: true,
        };
        let stopped = run(spare, t, sink, None, open, ability);
        unwind(spare, sink, payment);
        sink.truncate(mark);
        // The run read or made the random outcomes before the question it stopped at.
        let at = sink.asking.take_record().0.len();
        let hidden = sink.asking.take_hidden();
        let _ = sink.asking.take_enter_as_copy();
        let (Some(question), Some(&word)) = (stopped?, record.get(at)) else {
            break;
        };
        if matches!(question.candidates, Candidates::NumberRange(_)) {
            break;
        }
        // A pick is recorded as the card it took once a later run has shown it.
        let shown = r.random.checked_shr(u32::try_from(at).unwrap_or(u32::MAX));
        let by_slot = hidden || shown.is_some_and(|bits| bits & 1 != 0);
        let chose = if by_slot {
            let slot = hidden_pick_of::<L>(word);
            places(&question).find(|&c| match slot {
                Some(slot) => said(&question, c) == Some(Opt::Object(slot)),
                None => picked(&question, c).is_none(),
            })
        } else {
            Some(Choice(r.answer_in(at, word).into()))
        };
        if let Some(chosen) = chose.and_then(|c| said(&question, c)) {
            answers.push((question, chosen));
        }
        known = at + 1;
    }
    Ok(answers)
}

/// Runs the resolution, whose record is empty, from its start, giving it `answered` again.
pub(crate) fn resolve<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    answered: Answered<L>,
) -> Result<(), Full> {
    let mut answered = answered.into_iter();
    super::resolve(s, t, x, a)?;
    while let Pending::Resolving(r) = s.pending() {
        let (question, hidden) = (r.question.clone(), r.asks_hidden());
        // A question that now has one answer or none is not asked, so its old answer is
        // passed over.
        let again = answered.find_map(|(before, chosen)| {
            (alike(&before, &question))
                .then(|| places(&question).find(|&c| said(&question, c) == Some(chosen)))
                .flatten()
        });
        let Some(choice) = again else {
            return Ok(());
        };
        record_choice(&question, choice, hidden, |word| s.record_answer(word))?;
        super::resolve(s, t, x, a)?;
    }
    Ok(())
}

/// Whether two questions ask one player the same thing, whatever their candidates are.
fn alike<L: Layout>(a: &Decision<L>, b: &Decision<L>) -> bool {
    a.player == b.player
        && a.kind == b.kind
        && a.about == b.about
        && a.filter == b.filter
        && (a.prompt.purpose, a.prompt.part) == (b.prompt.purpose, b.prompt.part)
        && asked_for(a) == asked_for(b)
}

/// The player that the question is about where one player answers it for each player in turn, as
/// one more than their seat: "for each player, choose friend or foe"
/// ([`vellum_card::ChoiceEffect::CollectOptions`]) and whose life total each player gets
/// ([`vellum_card::ChoiceEffect::RedistributeLifeTotals`]). The count of any other prompt is an
/// amount, which may differ once a player has left.
fn asked_for<L: Layout>(d: &Decision<L>) -> Option<u16> {
    use vellum_card::Purpose;
    matches!(d.prompt.purpose, Purpose::OneOf | Purpose::ChoosePlayer).then_some(d.prompt.count)
}

fn places<L: Layout>(d: &Decision<L>) -> impl Iterator<Item = Choice> + use<L> {
    (0..d.len()).map(Choice::at)
}

/// What the answer `c` to `d` chooses, if that means the same in another list of candidates.
fn said<L: Layout>(d: &Decision<L>, c: Choice) -> Option<Opt<L>> {
    let option = (d.candidates.option(c)).or_else(|| d.candidates.object(c).map(Opt::Object))?;
    // These name a place on the stack or in a list made for the one question.
    (!matches!(option, Opt::Ability(_) | Opt::Trigger(_) | Opt::Plan(_))).then_some(option)
}
