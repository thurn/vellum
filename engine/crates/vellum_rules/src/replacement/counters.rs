//! Counters proposed before they are put on a permanent, and the replacement effects that
//! modify how many are put ([CR 616.1]).
//!
//! Implements: none. Applies the parent module's replacement rules to counters being put.
//!
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161

use vellum_kernel::query::Copiable;
use vellum_kernel::table::Capability;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::tokens::{
    Applied, Candidate, CandidateIn, Candidates, Change, Origin, OriginIn, choose, choose_ordered,
};
use vellum_card::{Filter, Players, Words};

use crate::card::{Ability, AbilityKind, ObjectAbility, Replaced, Replacement};
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Entry, ReplacementKind, Sink};
use crate::state::{CounterKind, State};
use crate::table::GameTable;

/// Counters proposed before they are put on a permanent: the proposal that replacement effects
/// of counters rewrite ([`counters`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Counters<L: Layout> {
    /// The permanent they are put on, or the object that is entering the battlefield with them.
    pub on: L::Slot,
    pub kind: CounterKind,
    pub amount: L::Count,
    /// True when an effect puts them ("If an effect would put one or more counters..."), and
    /// false for a cost (a loyalty ability's) or a turn-based action (a Saga's lore counter in
    /// its controller's precombat main phase). An event does not say what caused it, so each
    /// place that puts counters says which it is.
    pub by_effect: bool,
    /// The player who puts them, which "if you would put one or more counters" asks.
    pub by: Seat,
    /// True when a modular triggered ability puts them (see CR 702.43a), which "if a modular
    /// triggered ability would put" asks.
    pub modular: bool,
}

/// The object entering the battlefield that a proposal of [`entering_counters`] is about,
/// which the replacements' filters are asked of as it would exist on the battlefield.
#[derive(Clone, Copy)]
pub(crate) struct Entering<L: Layout> {
    pub entry: Entry<L>,
    pub copied: Option<Copiable<L>>,
    /// The player who will control it.
    pub controller: Seat,
    /// Its compleated ability, if life was paid for Phyrexian symbols of its spell, and how many
    /// fewer loyalty counters it enters with (see CR 702.150a).
    pub compleated: Option<(ObjectAbility, u8)>,
}

/// Whether an effect may replace counters put on a permanent: a static ability of a permanent
/// on the battlefield, or an effect that a resolved spell or ability started
/// ([`State::lasting_replacements`]). Two ANDs in a game with neither.
#[inline]
pub(crate) fn may_replace_counters<L: Layout>(s: &State<L>) -> bool {
    s.replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Counters))
        || s.has_lasting_replacements()
}

/// Whether an effect may replace counters that a permanent enters with: one that
/// [`may_replace_counters`] finds, or an ability of the entering permanent itself, which only a
/// game with such a card ([`Capability::ReplacesOwnCounters`]) looks for.
#[inline]
fn may_replace_entering_counters<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    may_replace_counters(s) || t.can(Capability::ReplacesOwnCounters)
}

/// Whether entering counters may be modified or prevented by a replacement effect or a
/// `PermanentRule::CantGetCounters` static ability.
#[inline]
pub(crate) fn may_modify_entering_counters<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    may_replace_entering_counters(s, t)
        || !t
            .rules_of(crate::state::RuleKind::PermanentCantGetCounters)
            .is_empty()
}

/// Applies the replacement effects of counters to `proposal`, about a permanent on the
/// battlefield, and returns the number of counters to put on it.
///
/// Gated on [`may_replace_counters`]: while nothing replaces counters being put, the
/// proposal's amount is returned.
///
/// [`Full`] if the rewritten number does not fit in the layout, if the layout's scratch lists
/// fill, or if a choice of order stops the run ([`super::answer`]).
#[inline]
pub(crate) fn counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: Counters<L>,
) -> Result<L::Count, Full> {
    if !may_replace_counters(s) || proposal.amount.is_zero() {
        return Ok(proposal.amount);
    }
    replaced(s, t, sink, proposal, None)
}

/// [`counters`] for an object entering the battlefield with counters (see [CR 122.6]): "Some
/// spells and abilities refer to counters being put on an object. This refers to putting
/// counters on that object while it's on the battlefield and also to an object that's given
/// counters as it enters the battlefield." The filters are asked of the object as it would
/// exist on the battlefield, under the player who would control it (see [CR 614.12]): "To
/// determine which replacement effects apply and how they apply, check the characteristics of
/// the permanent as it would exist on the battlefield".
///
/// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
#[inline]
pub(crate) fn entering_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: Counters<L>,
    entering: Entering<L>,
) -> Result<L::Count, Full> {
    if !may_replace_entering_counters(s, t) || proposal.amount.is_zero() {
        return Ok(proposal.amount);
    }
    replaced(s, t, sink, proposal, Some(entering))
}

/// [`counters`] once some permanent replaces counters being put: the loop of [CR 616.1]: "If
/// two or more replacement and/or prevention effects are attempting to modify the way an event
/// affects an object or player, the affected object's controller (or its owner if it has no
/// controller) or the affected player chooses one to apply". Each replacement applies at most
/// once ([CR 614.5]): "A replacement effect doesn't invoke itself repeatedly; it gets only one
/// opportunity to affect an event or any modified events that may replace that event." Once
/// chosen, the process repeats ([CR 616.1f]): "Once the chosen effect has been applied, this
/// process is repeated (taking into account only replacement or prevention effects that would
/// now be applicable) until there are no more left to apply." None of these is a
/// self-replacement effect or changes control, copies or turns a face (CR 616.1a to 616.1d),
/// so any may be chosen ([CR 616.1e]): "Any of the applicable replacement and/or prevention
/// effects may be chosen."
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
/// [CR 616.1e]: https://yawgatog.com/resources/magic-rules/#R6161e
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
#[cold]
#[inline(never)]
fn replaced<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut p: Counters<L>,
    entering: Option<Entering<L>>,
) -> Result<L::Count, Full> {
    let chooser = match entering {
        Some(e) => e.controller,
        None => s.controller(p.on),
    };
    let mut applied = Applied::<L>::default();
    while !p.amount.is_zero() {
        let found = candidates(s, t, p, entering, applied.as_slice())?;
        let ordered = none_left::<L>(p.amount, found.as_slice());
        let Some(c) = choose_ordered(s, t, sink, chooser, found.as_slice(), ordered)? else {
            break;
        };
        applied.push(Some(c.from))?;
        p.amount = c.change.apply(p.amount)?;
        // The replacement now puts them, so one that asks for an effect applies to a cost's
        // counters too (see [CR 614.16]): "These replacement effects apply if the effect of a
        // resolving spell or ability creates a token or puts a counter on a permanent, and
        // they also apply if another replacement or prevention effect does so, even if the
        // original event being modified wasn’t itself an effect."
        //
        // [CR 614.16]: https://yawgatog.com/resources/magic-rules/#R61416
        p.by_effect = true;
    }
    Ok(p.amount)
}

/// Whether the effects of `found` that take counters away can leave none of `amount`, while
/// another adds some. With none left no counters are put, and nothing is there to add to (see
/// CR 614.7), so the order of the two then matters.
fn none_left<L: Layout>(amount: L::Count, found: &[Option<CandidateIn<L>>]) -> bool {
    let (mut less, mut adds) = (0_u64, false);
    for c in found.iter().flatten() {
        if let Change::Minus(n) = c.change {
            less += u64::from(n);
        } else if let Change::Plus(_) = c.change {
            adds = true;
        }
    }
    adds && less > 0 && less >= amount.to_u64()
}

/// Whether, and how, `r` changes the number of `p`'s counters, before its filter and the player
/// who puts them are asked: the filter, that player if it names one, and the change.
fn counted<L: Layout>(
    r: &Replacement,
    p: &Counters<L>,
) -> Option<(&'static Filter, Option<Players>, Change)> {
    if let Replaced::ModularCounters(objects) = r.replaces {
        if !p.modular || p.kind != CounterKind::PlusOne {
            return None;
        }
        return Some((objects, None, Change::of(r.rewrite)?));
    }
    let Replaced::Counters {
        objects,
        kind,
        only_effects,
        by,
        players: _,
    } = r.replaces
    else {
        return None;
    };
    if kind.is_some_and(|k| k != p.kind) || (only_effects && !p.by_effect) {
        return None;
    }
    Some((objects, by, Change::of(r.rewrite)?))
}

/// The effects that apply to `p` now and are not among `applied`: the static abilities, in the
/// order of the battlefield, then the effects that resolved spells and abilities started, in
/// the order they began, and last those of the entering permanent itself.
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: Counters<L>,
    entering: Option<Entering<L>>,
    applied: &[Option<OriginIn<L>>],
) -> Result<Candidates<L>, Full> {
    let mut found = Candidates::<L>::default();
    let pick = move |slot, a: &Ability, r: &Replacement| {
        // A filter has no permanent to compare "this" with, so the slots are compared here.
        let of_another = r.is_of_its_own_counters() && slot != p.on;
        (a.kind() == AbilityKind::Replacement && !of_another)
            .then(|| Some((counted(r, &p)?, r.is_of_its_own_counters())))
            .flatten()
    };
    for (slot, ability, a, ((objects, by, change), own)) in
        super::replacements(s, t, ReplacementKind::Counters, pick)
    {
        let from = Origin::Ability(slot, ability);
        if applied.contains(&Some(from)) {
            continue;
        }
        let you = s.controller(slot);
        if !puts(s, by, p.by, you) {
            continue;
        }
        if !own && !accepts(s, t, p.on, (you, &s.words_of(slot)), objects, entering)? {
            continue;
        }
        crate::coverage::hit(a);
        found.push(Some(Candidate { from, change }))?;
    }
    // "Until end of turn, if you would put one or more +1/+1 counters on a creature you control":
    // "you" is the player who controlled the ability, whatever has become of its source, and the
    // creature is asked about now, since the effect changes neither the characteristics nor the
    // control of any object (see CR 611.2c). Two of them are two effects, each of which applies
    // once (CR 614.5).
    for at in s.lasting_replacements() {
        let from = Origin::Lasting(at.timestamp, at.source);
        let Some((objects, by, change)) =
            super::lasting::replacement_of(t, &at).and_then(|r| counted(r, &p))
        else {
            continue;
        };
        let words = s.words_by(None, at.effect.words);
        if !applied.contains(&Some(from))
            && puts(s, by, p.by, at.player)
            && accepts(s, t, p.on, (at.player, &words), objects, entering)?
        {
            found.push(Some(Candidate { from, change }))?;
        }
    }
    if let Some(e) = entering
        && t.can(Capability::ReplacesOwnCounters)
    {
        of_the_entering(s, t, p, e, applied, &mut found)?;
    }
    if p.kind == CounterKind::Loyalty
        && let Some((ability, fewer)) = entering.and_then(|e| e.compleated)
    {
        let from = Origin::Ability(p.on, ability);
        if !applied.contains(&Some(from)) {
            found.push(Some(Candidate {
                from,
                change: Change::Minus(fewer),
            }))?;
        }
    }
    Ok(found)
}

/// Adds to `found` the effects of the entering permanent's own abilities that change only the
/// counters put on it (see [CR 614.12]): "Such effects may come from the permanent itself if they
/// affect only that permanent (as opposed to a general subset of permanents that includes it)."
/// The abilities are those it would have on the battlefield, so an effect that removes them there
/// leaves none, and a permanent that enters as a copy has the copied ones.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
#[cold]
#[inline(never)]
fn of_the_entering<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: Counters<L>,
    e: Entering<L>,
    applied: &[Option<OriginIn<L>>],
    found: &mut Candidates<L>,
) -> Result<(), Full> {
    let values = super::entering::entering_values(s, t, p.on, e.entry, e.copied);
    if !values.may_replace(t).replaces(ReplacementKind::Counters) {
        return Ok(());
    }
    let entry = Entry {
        controller: Some(e.controller),
        ..e.entry
    };
    layers::entered(s, t, p.on, entry, e.copied, |as_it_would_exist| {
        let own = super::statics(as_it_would_exist, t, p.on, |_, r| {
            r.is_of_its_own_counters().then(|| counted(r, &p)).flatten()
        });
        for (ability, a, (_, by, change)) in own {
            let from = Origin::Ability(p.on, ability);
            if applied.contains(&Some(from)) || !puts(s, by, p.by, e.controller) {
                continue;
            }
            crate::coverage::hit(a);
            found.push(Some(Candidate { from, change }))?;
        }
        Ok(())
    })?
}

/// Whether `player` is one of those a replacement of counters names as putting them, read for
/// `you`, the controller of its permanent; one that names nobody applies whoever puts them.
fn puts<L: Layout>(s: &State<L>, by: Option<Players>, player: Seat, you: Seat) -> bool {
    by.is_none_or(|by| s.is_for(&by, player, you))
}

/// The rule change that a replacement of a player's counters starts for that player this turn
/// ([`vellum_card::Rewrite::OneThenChangeRule`]), with the card that says it. Two that applied to one
/// event start the same rule for the same player, so one is enough.
pub(crate) type Starts<L> = Option<(<L as Layout>::Card, &'static vellum_card::RuleChange)>;

/// Applies the replacement effects of counters to `amount` counters of `kind` that `by` would
/// give `player`, and returns the number to give and the rule one of them starts. Only a replacement that names players
/// applies, and none of those is limited to what an effect puts. The receiving player chooses
/// the order ([CR 616.1]): "the affected object's controller (or its owner if it has no
/// controller) or the affected player chooses one to apply".
///
/// Gated on [`ReplacementKind::Counters`], as [`counters`] is.
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
#[inline]
pub(crate) fn player_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    by: Seat,
    kind: CounterKind,
    amount: L::Count,
) -> Result<(L::Count, Starts<L>), Full> {
    if !s
        .replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Counters))
        || amount.is_zero()
    {
        return Ok((amount, None));
    }
    replaced_for_player(s, t, sink, player, by, kind, amount)
}

/// [`player_counters`] once some permanent replaces counters being put, in the loop of
/// [`replaced`].
#[cold]
#[inline(never)]
fn replaced_for_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    by: Seat,
    kind: CounterKind,
    mut amount: L::Count,
) -> Result<(L::Count, Starts<L>), Full> {
    let mut starts = None;
    let pick = move |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces:
                Replaced::Counters {
                    kind: only,
                    only_effects: false,
                    by,
                    players: Some(players),
                    ..
                },
            rewrite,
        } if a.kind() == AbilityKind::Replacement && only.is_none_or(|k| k == kind) => {
            Some((by, players, Change::of(rewrite)?))
        }
        _ => None,
    };
    let mut applied = Applied::<L>::default();
    while !amount.is_zero() {
        let mut found = Candidates::<L>::default();
        for (slot, ability, a, (putters, players, change)) in
            super::replacements(s, t, ReplacementKind::Counters, pick)
        {
            let you = s.controller(slot);
            let from = Origin::Ability(slot, ability);
            if applied.as_slice().contains(&Some(from))
                || !puts(s, putters, by, you)
                || !s.is_for(&players, player, you)
            {
                continue;
            }
            crate::coverage::hit(a);
            found.push(Some(Candidate { from, change }))?;
        }
        let Some(c) = choose(s, t, sink, player, found.as_slice())? else {
            break;
        };
        applied.push(Some(c.from))?;
        amount = c.change.apply(amount)?;
        if c.change == Change::One
            && let Origin::Ability(slot, ability) = c.from
        {
            starts = (s.abilities(t, slot))
                .find(|&(at, _)| at == ability)
                .and_then(|(_, a)| Some((s.definition(slot).record(t).0, a.rule()?)));
        }
    }
    Ok((amount, starts))
}

/// Whether the filter of a replacement accepts the object in `on`, read for the player who is
/// "you" in it and with the words of its text: the permanent as it is, or as it would exist on the
/// battlefield when it is entering.
fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    on: L::Slot,
    (you, words): (Seat, &Words),
    objects: &'static Filter,
    entering: Option<Entering<L>>,
) -> Result<bool, Full> {
    match entering {
        None => Ok(objects.matches(s, t, on, you, words)),
        Some(e) => {
            let entry = Entry {
                controller: Some(e.controller),
                ..e.entry
            };
            layers::entered(s, t, on, entry, e.copied, |as_it_would_exist| {
                objects.matches(as_it_would_exist, t, on, you, words)
            })
        }
    }
}
