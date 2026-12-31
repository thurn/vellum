//! Which source's damage a shield for the next time that any of several sources would deal damage
//! prevents ([`vellum_kernel::state::Shield::is_for_next_of_several`]), where several would deal some
//! at one time: "The next time a creature of the chosen type would deal damage to you this turn,
//! prevent that damage."
//!
//! What the sources deal at one time has no first among it, so the player who is dealt it chooses, as
//! they do for a shield of an amount (see [CR 615.7]). Each shield may be given another source. It
//! then waits for that source's damage, whichever is replaced first.
//!
//! Implements: none. The kernel's prevention module declares CR 615.7.
//!
//! [CR 615.7]: https://yawgatog.com/resources/magic-rules/#R6157

use vellum_kernel::UnsignedNumber as _;

use super::Part;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue as _};
use crate::replacement::damage::{Candidate, Change, Damage, Key, Prevented, affected, subject};
use crate::replacement::event::Recipient;
use crate::state::{ObjectRef, State};

/// The damage of `source` to `to` that the shield `by` waits for.
pub(in crate::replacement::damage) struct Awaited<L: Layout> {
    by: Key<L::Slot>,
    source: ObjectRef<L>,
    to: Recipient<L>,
}

/// Whether `c` is such a shield.
pub(super) fn is_one<L: Layout>(s: &State<L>, c: &Candidate<L::Slot>) -> bool {
    matches!(c.key, Key::Shield(_))
        && matches!(c.change, Change::PreventNextTime | Change::PreventLinked)
        && s.is_for_next_of_several(c.at)
}

impl<L: Layout> Prevented<L> {
    /// Asks which source's damage each such shield prevents, and takes that off the `parts`. Nothing is
    /// asked where one source is left, or where shields like it are enough for all of them.
    pub(super) fn choose_next_times(
        &mut self,
        game: &mut Game<'_, L>,
        parts: &mut [Part<L>],
    ) -> Result<(), Full> {
        let mut shields: Vec<Candidate<L::Slot>> = Vec::new();
        for found in parts.iter().flat_map(|part| &part.next_times) {
            if shields.iter().all(|other| other.key != found.key) {
                shields.push(*found);
            }
        }
        for (at, by) in shields.iter().enumerate() {
            // The first part of each source, and how many of its tokens still deal damage.
            let mut sources: Vec<(usize, u64)> = Vec::new();
            for (place, part) in parts.iter().enumerate() {
                let source = part.damage.source;
                if part.amount > 0
                    && meets(part, by)
                    && (sources.iter()).all(|&(first, _)| parts[first].damage.source != source)
                {
                    let tokens = part.amount.div_ceil(part.damage.amount.to_u64());
                    sources.push((place, tokens));
                }
            }
            let Some(&(first, _)) = sources.first() else {
                continue;
            };
            let like_it = |other: &&Candidate<L::Slot>| {
                other.change == by.change
                    && (parts.iter()).all(|part| meets(part, by) == meets(part, other))
            };
            let enough = 1 + shields[at + 1..].iter().filter(like_it).count() as u64;
            let dealers = (sources.iter()).fold(0, |n: u64, &(_, more)| n.saturating_add(more));
            let chosen = if sources.len() == 1 || dealers <= enough {
                first
            } else {
                let of: Vec<_> = sources.iter().map(|&(at, _)| parts[at].damage).collect();
                sources[ask(game, by, &of)?].0
            };
            let source = parts[chosen].damage.source;
            for part in parts.iter_mut() {
                if part.damage.source == source && meets(part, by) {
                    let each = part.damage.amount.to_u64();
                    part.amount = part.amount.saturating_sub(each);
                    self.awaited.push(Awaited {
                        by: by.key,
                        source,
                        to: part.damage.to,
                    });
                }
            }
        }
        Ok(())
    }

    /// Notes that the damage of `source` to `to` is being replaced now.
    pub(super) fn meets_its_shields(&mut self, source: ObjectRef<L>, to: Recipient<L>) {
        self.awaited
            .retain(|awaited| awaited.source != source || awaited.to != to);
    }

    /// Whether the shield `by` waits for the damage of another source than `source`. Once that was
    /// replaced, a shield that it left unused applies to any.
    pub(in crate::replacement::damage) fn awaits_another(
        &self,
        by: Key<L::Slot>,
        source: ObjectRef<L>,
    ) -> bool {
        let mut awaited = self.awaited.iter().filter(|awaited| awaited.by == by);
        awaited
            .next()
            .is_some_and(|awaited| awaited.source != source)
    }
}

fn meets<L: Layout>(part: &Part<L>, by: &Candidate<L::Slot>) -> bool {
    part.next_times.iter().any(|found| found.key == by.key)
}

/// Asks the player who is dealt the damage `of` several sources, or who controls what is, which of them
/// the shield `by` applies to, and returns its place.
fn ask<L: Layout>(
    game: &mut Game<'_, L>,
    by: &Candidate<L::Slot>,
    of: &[Damage<L>],
) -> Result<usize, Full> {
    let (s, t, first) = (game.state(), game.table(), &of[0]);
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    for damage in of {
        options.push(Opt::Object(damage.source.slot))?;
    }
    let shield = (s.shields_for(subject(first.to), first.source, first.combat))
        .find(|shield| shield.at == by.at);
    let shown = match shield {
        Some(shield) => crate::replacement::damage::shown(s, t, shield.source)?,
        None => None,
    };
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let player = affected(s, first.to);
    let question = Decision::options(player, DecisionKind::ChooseObject, options, prompt)
        .about(shown.map_or(Bitboard::EMPTY, Bitboard::single));
    let answer = crate::replacement::answer(game.state, game.sink, &question)?;
    let answer = question.candidates.option(answer);
    let chosen = of
        .iter()
        .position(|damage| Some(Opt::Object(damage.source.slot)) == answer);
    Ok(chosen.expect("an answer among the sources"))
}
