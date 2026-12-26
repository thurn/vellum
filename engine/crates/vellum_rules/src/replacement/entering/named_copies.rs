//! "The next time one or more creatures or planeswalkers enter this turn, they enter as copies of
//! the chosen creature": a copy that an effect of a resolved spell or ability gives a permanent as
//! it enters ([`Rewrite::EnterAsCopyOf`]), where its own ability would give it one its controller
//! chooses ([`super::copying`]).
//!
//! Implements: none. The parent module declares the rules of entering replacements (CR 614.12).

use vellum_card::prompt::Purpose;
use vellum_card::{Filter, Prompt, Replaced, Replacement, Rewrite, Words};
use vellum_kernel::query::Copiable;

use super::super::{Move, answer, damage, lasting};
use super::entering_player;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Entry, Sink};
use crate::state::{LastingReplacementAt, State, Zone};
use crate::table::{Capability, GameTable};

/// Whether an effect in force has the next objects to enter do so as copies. One AND in a game with
/// no such card.
#[inline]
pub(crate) fn next_enters_as_copy<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    t.can(Capability::CopiesToEnter) && s.lasting_replacements().any(|at| copies(t, &at).is_some())
}

/// The filter of the objects that `at` has enter as copies, if it is such an effect.
fn copies<L: Layout>(t: &GameTable, at: &LastingReplacementAt<L>) -> Option<&'static Filter> {
    match lasting::replacement_of(t, at)? {
        Replacement {
            replaces: Replaced::NextEnter(objects),
            rewrite: Rewrite::EnterAsCopyOf(_),
        } => Some(objects),
        _ => None,
    }
}

/// The effects that have applied to one entering object, each by its card and its timestamp: each
/// "gets only one opportunity to affect an event" (see CR 614.5).
pub(super) struct Applied<L: Layout> {
    done: Vec<(L::Card, u16)>,
    /// The one its controller chose to apply after the others.
    last: Option<(L::Card, u16)>,
}

impl<L: Layout> Applied<L> {
    pub(super) fn new() -> Self {
        Self {
            done: Vec::new(),
            last: None,
        }
    }
}

/// The copiable values of the permanent such an effect names, and its X if they are an X/X token's
/// ([`sized_x`](crate::zones::tokens::sized_x)).
pub(super) type Original<L> = (Copiable<L>, <L as Layout>::Count);

/// The copiable values that the next of these effects gives the object of `proposal`, which has
/// those of `copied` by now if it copies something, with the X of a copied X/X token. None once no
/// effect that has not `applied` accepts it, read as it would exist on the battlefield (see
/// CR 614.12). Where several do, its controller chooses their order (see [CR 616.1c]): "If any of the
/// replacement and/or prevention effects would cause an object to become a copy of another object
/// as it enters the battlefield, one of them must be chosen." The one applied last says what it is a
/// copy of, so that is what they are asked. The effect ends once the batch that it applied to is ready to enter
/// ([`lasting::use_up`]).
///
/// The values are those the permanent has now, or had as it left the battlefield (see
/// [CR 608.2h]): "the effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 616.1c]: https://yawgatog.com/resources/magic-rules/#R6161c
#[cold]
#[inline(never)]
pub(super) fn next<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &Move<L>,
    copied: Option<Copiable<L>>,
    applied: &mut Applied<L>,
) -> Result<Option<Original<L>>, Full> {
    let slot = proposal.slot;
    let controller = entering_player(s, slot, proposal.entry.controller);
    let as_it_enters = Entry {
        controller: Some(controller),
        ..proposal.entry
    };
    let mut found = Vec::new();
    for at in s.lasting_replacements() {
        let Some(objects) = copies(t, &at) else {
            continue;
        };
        let words = Words::of_color_changes(at.effect.colors);
        if !applied.done.contains(&(at.source, at.timestamp))
            && layers::entered(s, t, slot, as_it_enters, copied, |as_it_would_exist| {
                objects.matches(as_it_would_exist, t, slot, at.player, &words)
            })?
            && let Some(values) = original(s, t, &at)
        {
            found.push((at, values));
        }
    }
    if applied.last.is_none() && !(found.windows(2)).all(|two| two[0].0.about == two[1].0.about) {
        applied.last = last(s, t, sink, slot, controller, &found)?;
    }
    let waits = |at: &LastingReplacementAt<L>| applied.last == Some((at.source, at.timestamp));
    let next = (found.as_slice().iter().find(|(at, _)| !waits(at))).or_else(|| found.first());
    let Some(&(at, values)) = next else {
        return Ok(None);
    };
    applied.done.push((at.source, at.timestamp));
    sink.entered_once.push((slot, at.source, at.timestamp));
    Ok(Some(values))
}

/// Which of the effects `found` applies last to the object in `slot`, as its `controller` chooses
/// by the permanent it copies, or by the card that made the effect where that permanent has left for
/// a hidden zone.
fn last<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    controller: Seat,
    found: &[(LastingReplacementAt<L>, Original<L>)],
) -> Result<Option<(L::Card, u16)>, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    let mut shown = Vec::new();
    for (at, _) in found {
        let original = (at.about.map(|of| of.slot)).filter(|&slot| {
            matches!(
                s.object(slot).zone(),
                Zone::Battlefield | Zone::Graveyard | Zone::Exile
            )
        });
        let card = match original {
            Some(slot) => Some(slot),
            None => damage::shown(s, t, at.source)?,
        };
        if let Some(card) = card.map(Opt::Object)
            && !options.as_slice().contains(&card)
        {
            options.push(card)?;
            shown.push((card, (at.source, at.timestamp)));
        }
    }
    if options.is_empty() {
        return Ok(None);
    }
    let d = Decision::options(
        controller,
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::EnterAsCopy).most(1),
    )
    .about(Bitboard::single(slot));
    let chosen = d.candidates.option(answer(s, sink, &d)?);
    Ok((shown.as_slice().iter())
        .find_map(|&(card, effect)| (chosen == Some(card)).then_some(effect)))
}

/// What the permanent that `at` has objects enter as copies of gives them.
fn original<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &LastingReplacementAt<L>,
) -> Option<Original<L>> {
    let of = at.about?;
    let (values, x) = if s.is_current(of) {
        (s.copiable(of.slot), s.x_of(of.slot))
    } else {
        (s.last_known(of)?.copiable, at.x)
    };
    let values = values
        .recorded(t)
        .with_flipped_status(t, false)
        .as_entering(t);
    Some((values, crate::zones::tokens::sized_x(t, values, x)))
}
