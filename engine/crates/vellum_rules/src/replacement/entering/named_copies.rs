//! "The next time one or more creatures or planeswalkers enter this turn, they enter as copies of
//! the chosen creature": a copy that an effect of a resolved spell or ability gives a permanent as
//! it enters ([`Rewrite::EnterAsCopyOf`]), or "nontoken creatures you control enter as a copy of
//! enchanted creature" or "creatures you control enter as a copy of this creature", which a static
//! ability gives it, where its own ability would give it one its controller chooses
//! ([`super::copying`]).
//!
//! Implements: none. The parent module declares the rules of entering replacements (CR 614.12).

use vellum_card::prompt::Purpose;
use vellum_card::{
    Ability, AbilityKind, Filter, ObjectAbility, Objects, Prompt, Replaced, Replacement, Rewrite,
    Words,
};
use vellum_kernel::memos::Inherited;
use vellum_kernel::query::Copiable;

use super::super::{Move, answer, damage, lasting, replacements};
use super::entering_player;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::profile::Stops;
use crate::replacement::event::{Entry, ReplacementKind, Sink};
use crate::state::{LastingReplacementAt, ObjectRef, State, Zone};
use crate::table::{Capability, GameTable};

/// Whether an effect in force has objects enter as copies of a permanent: one of a resolved spell or
/// ability, or a static ability of a permanent on the battlefield. One AND in a game with no such
/// card.
#[inline]
pub(crate) fn enters_as_named_copy<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    t.can(Capability::CopiesToEnter)
        && (s.lasting_replacements().any(|at| copies(t, &at).is_some())
            || statics(s, t).next().is_some())
}

/// [`enters_as_named_copy`] of tokens: not where each such effect says "nontoken", so that tokens
/// still enter as one stack beside Infinite Reflection.
#[inline]
pub(crate) fn tokens_enter_as_named_copy<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    t.can(Capability::CopiesToEnter)
        && ((s.lasting_replacements())
            .filter_map(|at| copies(t, &at))
            .chain(statics(s, t).map(|(.., (objects, _))| objects)))
        .any(|objects| !refuses_tokens(objects))
}

/// Whether `filter` says "nontoken", alone or beside other qualities.
fn refuses_tokens(filter: &Filter) -> bool {
    matches!(filter, Filter::Not(Filter::Token))
        || matches!(filter, Filter::All(parts) if parts.iter().any(refuses_tokens))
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

/// The filter of the objects that a static ability has enter as copies, and what they copy: what its
/// permanent is attached to ([`Objects::AttachedTo`]) or that permanent ([`Objects::This`]).
type StaticCopy = (&'static Filter, Objects);

/// The static abilities in force that have objects enter as copies of what their permanent is
/// attached to ([`Replacement::enter_as_copies_of_host`]) or of that permanent
/// ([`Replacement::enter_as_copies_of_this`]): each permanent, the place of the ability, the
/// ability, and its filter with what it names. Only a permanent already on the battlefield has one, so
/// none applies to its own permanent or to what enters with it (see CR 614.12).
fn statics<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
) -> impl Iterator<Item = (L::Slot, ObjectAbility, &'static Ability, StaticCopy)> + 'a {
    let enters = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces:
                Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite: Rewrite::EnterAsCopyOf(of @ (Objects::AttachedTo | Objects::This)),
        } if a.kind() == AbilityKind::Replacement => Some((objects, of)),
        _ => None,
    };
    let any = (s.replacing()).is_some_and(|r| r.replaces(ReplacementKind::Entry));
    any.then(|| replacements(s, t, ReplacementKind::Entry, enters))
        .into_iter()
        .flatten()
}

/// What tells one of these effects from another: each "gets only one opportunity to affect an event"
/// (see CR 614.5).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Which<L: Layout> {
    /// The effect that a card's spell or ability started at this timestamp.
    Started(L::Card, u16),
    /// The static ability of the permanent in this slot.
    Static(L::Slot, ObjectAbility),
}

/// The effects that have applied to one entering object.
pub(super) struct Applied<L: Layout> {
    done: Vec<Which<L>>,
    /// The one its controller chose to apply after the others.
    last: Option<Which<L>>,
}

impl<L: Layout> Applied<L> {
    pub(super) fn new() -> Self {
        Self {
            done: Vec::new(),
            last: None,
        }
    }
}

/// The copiable values of the permanent such an effect names, and what a copy of it
/// remembers ([`inherited`](crate::zones::tokens::inherited)).
pub(super) type Original<L> = (Copiable<L>, Inherited<L>);

/// An effect that applies to the entering object.
struct Found<L: Layout> {
    which: Which<L>,
    /// The permanent it copies.
    about: Option<ObjectRef<L>>,
    /// What shows the effect to a player: the card of the spell or ability that started it, or the
    /// permanent whose static ability it is.
    by: Shown<L>,
    values: Original<L>,
    /// The ability, for a static one, to count it as covered once it applies.
    ability: Option<&'static Ability>,
}

/// What shows an effect whose copied permanent has left for a hidden zone.
#[derive(Clone, Copy)]
enum Shown<L: Layout> {
    Card(L::Card),
    Permanent(L::Slot),
}

/// The copiable values that the next of these effects gives the object of `proposal`, which has
/// those of `copied` by now if it copies something, with the X of a copied X/X token. None once no
/// effect that has not `applied` accepts it, read as it would exist on the battlefield (see
/// CR 614.12). Where several do, its controller chooses their order (see [CR 616.1c]): "If any of the
/// replacement and/or prevention effects would cause an object to become a copy of another object
/// as it enters the battlefield, one of them must be chosen." The one applied last says what it is a
/// copy of, so that is what they are asked, unless every order gives the same values, as two of the
/// same creature that each have others enter as copies of themselves do. One about the next objects to enter ends once the batch
/// that it applied to is ready to enter ([`lasting::use_up`]), and a static ability applies for as
/// long as its permanent has it.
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
    let found = effects(s, t, (slot, proposal.entry), copied, applied)?;
    if applied.last.is_none() && order_matters(&found) {
        applied.last = last(s, t, sink, slot, controller, &found)?;
    }
    let next = (found.iter().find(|each| applied.last != Some(each.which))).or(found.first());
    let Some(next) = next else {
        return Ok(None);
    };
    applied.done.push(next.which);
    if let Which::Started(source, timestamp) = next.which {
        sink.entered_once.push((slot, source, timestamp));
    }
    if let Some(ability) = next.ability {
        crate::coverage::hit(ability);
    }
    Ok(Some(next.values))
}

/// The effects that have not `applied` and accept the object in `slot`, entering as `entry` says
/// with the values of `copied` if it copies something, read as it would exist on the battlefield
/// (see CR 614.12).
fn effects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (slot, entry): (L::Slot, Entry<L>),
    copied: Option<Copiable<L>>,
    applied: &Applied<L>,
) -> Result<Vec<Found<L>>, Full> {
    let as_it_enters = Entry {
        controller: Some(entering_player(s, slot, entry.controller)),
        ..entry
    };
    let accepts = |objects: &Filter, you: Seat, words: &Words| {
        layers::entered(s, t, slot, as_it_enters, copied, |as_it_would_exist| {
            objects.matches(as_it_would_exist, t, slot, you, words)
        })
    };
    let mut found = Vec::new();
    for at in s.lasting_replacements() {
        let Some(objects) = copies(t, &at) else {
            continue;
        };
        let which = Which::Started(at.source, at.timestamp);
        let words = s.words_by(None, at.effect.words);
        if !applied.done.contains(&which)
            && accepts(objects, at.player, &words)?
            && let Some(values) = original(s, t, &at)
        {
            found.push(Found {
                which,
                about: at.about,
                by: Shown::Card(at.source),
                values,
                ability: None,
            });
        }
    }
    for (p, place, ability, (objects, of)) in statics(s, t) {
        let which = Which::Static(p, place);
        let original = if let Objects::This = of {
            Some(p)
        } else {
            s.object(p).attached_to()
        };
        if !applied.done.contains(&which)
            && let Some(original) = original
            && accepts(objects, s.controller(p), &s.words_of(p))?
        {
            found.push(Found {
                which,
                about: Some(s.object_ref(original)),
                by: Shown::Permanent(p),
                values: entering_values_of(t, s.copiable_to_copy(original), s.inherited(original)),
                ability: Some(ability),
            });
        }
    }
    Ok(found)
}

/// Whether the effects `found` give different values, so that their order matters.
fn order_matters<L: Layout>(found: &[Found<L>]) -> bool {
    let alike = |a: &Found<L>, b: &Found<L>| a.about == b.about || a.values == b.values;
    !found.windows(2).all(|two| alike(&two[0], &two[1]))
}

/// What a land would copy by these effects, found before it moves.
pub(crate) struct Foreseen<L: Layout> {
    pub(crate) values: Copiable<L>,
    /// Whether the move asks its controller to order the effects. A land being played is not
    /// asked, so it takes the first answer.
    pub(crate) asks_order: bool,
}

/// The values [`next`] ends up giving the land in `slot`, entering as `entry` says with the values
/// of `copied` if it copies something, so that the questions of the copied card (see CR 707.5)
/// can be asked before it moves. None where no effect accepts it.
#[cold]
#[inline(never)]
pub(crate) fn foreseen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<Foreseen<L>>, Full> {
    if !enters_as_named_copy(s, t) {
        return Ok(None);
    }
    let found = effects(s, t, (slot, entry), copied, &Applied::new())?;
    let Some(first) = found.first() else {
        return Ok(None);
    };
    let mut foreseen = Foreseen {
        values: first.values.0,
        asks_order: false,
    };
    if order_matters(&found) {
        let controller = entering_player(s, slot, entry.controller);
        if let Some((d, shown)) = order_question(s, t, slot, controller, &found)? {
            foreseen.asks_order = d.len() > 1 || s.profile().stops == Stops::Forced;
            // The effect whose card is offered first is the one applied last.
            let last = shown.first().map(|&(_, which)| which);
            if let Some(last) = found.iter().find(|each| Some(each.which) == last) {
                foreseen.values = last.values.0;
            }
        }
    }
    Ok(Some(foreseen))
}

/// The question which of the effects `found` applies last to the object in `slot`, which its
/// `controller` chooses by the permanent it copies, or by what made the effect where that permanent
/// has left for a hidden zone, and the effect each card offered stands for.
#[allow(
    clippy::type_complexity,
    reason = "a question and what its options mean"
)]
fn order_question<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    found: &[Found<L>],
) -> Result<Option<(Decision<L>, Vec<(Opt<L>, Which<L>)>)>, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    let mut shown = Vec::new();
    for each in found {
        let original = (each.about.map(|of| of.slot)).filter(|&slot| {
            matches!(
                s.object(slot).zone(),
                Zone::Battlefield | Zone::Graveyard | Zone::Exile
            )
        });
        let card = match original {
            Some(slot) => Some(slot),
            None => match each.by {
                Shown::Card(card) => damage::shown(s, t, card)?,
                Shown::Permanent(p) => Some(p),
            },
        };
        if let Some(card) = card.map(Opt::Object)
            && !options.as_slice().contains(&card)
        {
            options.push(card)?;
            shown.push((card, each.which));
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
    Ok(Some((d, shown)))
}

/// Which of the effects `found` applies last to the object in `slot`, as its `controller` chooses
/// ([`order_question`]).
fn last<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    controller: Seat,
    found: &[Found<L>],
) -> Result<Option<Which<L>>, Full> {
    let Some((d, shown)) = order_question(s, t, slot, controller, found)? else {
        return Ok(None);
    };
    let chosen = d.candidates.option(answer(s, sink, &d)?);
    Ok((shown.iter()).find_map(|&(card, effect)| (chosen == Some(card)).then_some(effect)))
}

/// What the permanent that `at` has objects enter as copies of gives them.
fn original<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &LastingReplacementAt<L>,
) -> Option<Original<L>> {
    let of = at.about?;
    let (values, remembered) = if s.is_current(of) {
        (s.copiable_to_copy(of.slot), s.inherited(of.slot))
    } else {
        let row = s.last_known(of)?;
        (row.copiable.without_full_text(t), row.inherited)
    };
    Some(entering_values_of(t, values, remembered))
}

/// What a permanent that enters as a copy of one with `values` that remembers `remembered` takes from it.
fn entering_values_of<L: Layout>(
    t: &GameTable,
    values: Copiable<L>,
    remembered: Inherited<L>,
) -> Original<L> {
    let values = values
        .recorded(t)
        .with_flipped_status(t, false)
        .as_entering(t);
    (
        values,
        crate::zones::tokens::inherited(t, values, remembered),
    )
}
