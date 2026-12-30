//! Which of one creature's combat damage an ability prevents that prevents X of all of it, where the
//! creature deals damage to several recipients ([`vellum_card::Rewrite::PreventCountedPerSource`]).
//!
//! The controller of the permanent with the ability chooses, as for a shield that prevents some of
//! the damage dealt at one time (see [CR 615.7]): "If damage would be dealt to the shielded permanent
//! or player by two or more applicable sources at the same time, the player or the controller of the
//! permanent chooses which damage the shield prevents." They pick what the prevention protects first,
//! and whatever it still prevents goes to the next.
//!
//! [CR 615.7]: https://yawgatog.com/resources/magic-rules/#R6157
//!
//! Implements: none. Orders damage for the prevention that the replacement module applies.

use vellum_kernel::UnsignedNumber as _;

use super::Assignment;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::replacement::Preventable;
use crate::layout::{Layout, Queue as _};
use crate::replacement::Damage;
use crate::replacement::damage::{most_prevented_of_source, prevents_of_source};
use crate::replacement::event::{Dealers, Recipient, Sink};
use crate::state::State;
use crate::table::GameTable;

/// `assigned` with the damage of each source in the order that the prevention applies to it, or none
/// where it stays as it is. Nothing is asked where the source damages one recipient that the ability
/// protects, or where all of its damage is prevented.
#[cold]
#[inline(never)]
pub(super) fn chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    assigned: &[Assignment<L>],
) -> Result<Option<Vec<Assignment<L>>>, Full> {
    if !prevents_of_source(s, t) {
        return Ok(None);
    }
    let mut ordered = None;
    for (at, first) in assigned.iter().enumerate() {
        if (assigned[..at].iter()).any(|earlier| earlier.source == first.source) {
            continue;
        }
        // The places in the list of this source's damage that the ability protects from.
        let mut places = Vec::new();
        let mut protects = None;
        for (place, a) in assigned.iter().enumerate().skip(at) {
            let Some(to) = a.to.filter(|_| a.source == first.source) else {
                continue;
            };
            let damage = Damage {
                source: a.source,
                to,
                amount: a.amount,
                dealers: Dealers::ONE,
                combat: true,
                preventable: Preventable::Yes,
                shielded: false,
            };
            if let Some((by, n)) = most_prevented_of_source(s, t, &damage)? {
                places.push(place);
                protects.get_or_insert((by, n));
            }
        }
        let Some((by, mut left)) = protects else {
            continue;
        };
        let mut waiting = places.clone();
        let mut order = Vec::new();
        while waiting.len() > 1 && left > 0 {
            let amounts = waiting.iter().map(|&place| assigned[place].amount.to_u64());
            if amounts.fold(0, u64::saturating_add) <= left {
                break;
            }
            let place = waiting.remove(pick(s, sink, by, assigned, &waiting)?);
            left = left.saturating_sub(assigned[place].amount.to_u64());
            order.push(place);
        }
        if order.is_empty() {
            continue;
        }
        order.append(&mut waiting);
        let ordered = ordered.get_or_insert_with(|| assigned.to_vec());
        for (&into, &from) in places.iter().zip(&order) {
            ordered[into] = assigned[from];
        }
    }
    Ok(ordered)
}

/// Asks the controller of the permanent in `by` which of the damage at the places `waiting` in
/// `assigned` is prevented first, by its recipient, and returns its index in `waiting`.
fn pick<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    by: L::Slot,
    assigned: &[Assignment<L>],
    waiting: &[usize],
) -> Result<usize, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    let recipient = |place: usize| match assigned[place].to.expect("damage with a recipient") {
        Recipient::Player(player) => Opt::Player(player),
        Recipient::Permanent(permanent) => Opt::Object(permanent.slot),
    };
    for &place in waiting {
        options.push(recipient(place))?;
    }
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let question = Decision::options(
        s.controller(by),
        DecisionKind::ChooseObject,
        options,
        prompt,
    )
    .about(Bitboard::single(by));
    let answer = crate::replacement::answer(s, sink, &question)?;
    let answer = question.candidates.option(answer);
    let picked = waiting
        .iter()
        .position(|&place| Some(recipient(place)) == answer);
    Ok(picked.expect("an answer among the recipients"))
}
