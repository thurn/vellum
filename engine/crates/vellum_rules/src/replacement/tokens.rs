//! Token creation proposed before the tokens are made, and the replacement effects that
//! modify how many tokens an effect creates ([CR 616.1]).
//!
//! Implements: none. Applies the parent module's replacement rules to token creation.
//!
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161

use vellum_card::prompt::{Place, Purpose};
use vellum_card::{AddedToken, Prompt, Span, Types};
use vellum_kernel::{Number, UnsignedNumber};

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, ObjectAbility, Replaced, Replacement, Rewrite};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::query::Copiable;
use crate::replacement::event::{ReplacementKind, Sink};
use crate::state::{Count, State, Zone};
use crate::table::GameTable;

/// Token creation proposed before the tokens are made: the proposal that replacement effects
/// of token creation rewrite ([`tokens`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Tokens<L: Layout> {
    pub controller: Seat,
    /// The copiable values of the tokens, which say what card types they have.
    pub what: Copiable<L>,
    pub count: L::Count,
    /// True when an effect creates the tokens ("If an effect would create one or more
    /// tokens...").
    pub by_effect: bool,
}

/// The tokens of other kinds that replacement effects create beside those an effect creates
/// ([`Rewrite::PlusToken`], [`Rewrite::PlusTokenTo`]), and how many of each. A list that is empty without allocating, as
/// it is in every game without such an effect.
pub(crate) type AddedTokens<L> = Vec<(AddedToken, <L as Layout>::Count)>;

/// Applies the replacement effects of token creation to `proposal` and returns the number of
/// tokens to create. The tokens of other kinds to create with them are put in `added`.
///
/// Gated on [`ReplacementKind::Tokens`]: while no permanent on the battlefield replaces token
/// creation, the proposal's count is returned after one test of [`State::replacing`].
///
/// [`Full`] if the rewritten number does not fit in the layout, if the layout's scratch lists
/// fill, or if a choice of order stops the run ([`super::answer`]).
#[inline]
pub(crate) fn tokens<L: Layout>(
    game: &mut Game<'_, L>,
    proposal: Tokens<L>,
    added: &mut AddedTokens<L>,
) -> Result<L::Count, Full> {
    if !game
        .state()
        .replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Tokens))
    {
        return Ok(proposal.count);
    }
    if !proposal.by_effect || proposal.count.is_zero() {
        return Ok(proposal.count);
    }
    let types = proposal.what.types(game.table());
    replaced(game, proposal, types, &mut [], added)
}

/// [`tokens`] for tokens of several kinds that an effect creates together under `controller`'s
/// control, `counts` of each: one event, to which each replacement effect applies once
/// ([CR 614.5]): "it gets only one opportunity to affect an event". One that multiplies the
/// number applies to every kind, and one that adds a token adds it once, to the first kind if it
/// is one of those tokens. One that asks for tokens of a card type applies if any kind has it. No
/// count is zero.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
pub(crate) fn tokens_of_kinds<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    kinds: &[(Copiable<L>, L::Count, L::Count)],
    counts: &mut [L::Count],
    added: &mut AddedTokens<L>,
) -> Result<(), Full> {
    let replacing = game.state().replacing();
    if !replacing.is_some_and(|r| r.replaces(ReplacementKind::Tokens)) {
        return Ok(());
    }
    let (Some((first, others)), Some(&(what, ..))) = (counts.split_first_mut(), kinds.first())
    else {
        return Ok(());
    };
    let types = types_of(game.table(), kinds.iter().map(|&(what, ..)| what));
    let proposal = Tokens {
        controller,
        what,
        count: *first,
        by_effect: true,
    };
    *first = replaced(game, proposal, types, others, added)?;
    Ok(())
}

/// Every card type that one of the tokens with the values `kinds` has: a copy's exceptions count,
/// as "except it's an artifact in addition to its other types" does (see CR 707.9b).
fn types_of<L: Layout>(t: &GameTable, kinds: impl Iterator<Item = Copiable<L>>) -> Types {
    kinds.fold(Types::NONE, |all, what| all.union(what.types(t)))
}

/// The card types of a token that a replacement effect adds.
fn added_types<L: Layout>(t: &GameTable, token: AddedToken) -> Types {
    crate::zones::tokens::predefined::<L>(t, token.0).types(t)
}

/// Adds the tokens of the replacement effects that apply to the tokens of an event only once
/// [`copies_instead`] has made them copies of `copied` ([CR 616.1f]): "Once the chosen effect has
/// been applied, this process is repeated (taking into account only replacement or prevention
/// effects that would now be applicable)". Those are the effects that ask for tokens of a card
/// type ([`Rewrite::PlusTokenTo`]) that the copies have and that none of the tokens with the
/// values `before`, nor of those in `added`, had: an effect that had one to apply to has applied.
///
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
#[cold]
#[inline(never)]
pub(crate) fn added_to_copies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    before: impl Iterator<Item = Copiable<L>>,
    copied: Copiable<L>,
    added: &mut AddedTokens<L>,
) {
    let mut had = types_of(t, before);
    for &(token, _) in added.iter() {
        had = had.union(added_types::<L>(t, token));
    }
    let has = copied.types(t);
    let pick = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Tokens { players, .. },
            rewrite: Rewrite::PlusTokenTo(types, token),
        } if a.kind() == AbilityKind::Replacement
            && types.intersects(has)
            && !types.intersects(had) =>
        {
            Some((players, token))
        }
        _ => None,
    };
    for (slot, _, a, (players, token)) in super::replacements(s, t, ReplacementKind::Tokens, pick) {
        if crate::filter::is_for(&players, controller, s.controller(slot)) {
            crate::coverage::hit(a);
            added.push((token, L::Count::ONE));
        }
    }
}

/// Whether every replacement effect of token creation on the battlefield multiplies the
/// number, as "twice that many of those tokens are created instead" does: then several events
/// that each create tokens may be applied as one event creating their sum, since each
/// multiplier applies once to every event ([CR 614.5]): "A replacement effect doesn't invoke
/// itself repeatedly; it gets only one opportunity to affect an event". A product of multipliers
/// applied to the sum is the sum of it applied to each. An addition ("those tokens plus an
/// additional one") applies once per event, so it would add less to the sum, and a rewrite of
/// another kind is not read here.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
pub(crate) fn only_multiplied<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let pick = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Tokens { .. },
            rewrite,
        } if a.kind() == AbilityKind::Replacement => Some(Change::of(rewrite)),
        _ => None,
    };
    super::replacements(s, t, ReplacementKind::Tokens, pick)
        .all(|(.., change)| matches!(change, Some(Change::Multiply(_))))
}

/// What a replacement effect of a number (tokens created, counters put) does to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Change {
    /// Multiplies the count by N.
    Multiply(u8),
    /// Adds N to the count.
    Plus(u8),
    /// Adds a token of another kind beside those counted ([`Rewrite::PlusToken`],
    /// [`Rewrite::PlusTokenTo`]).
    PlusToken(AddedToken),
}

impl Change {
    /// `n` rewritten, or [`Full`] when the result does not fit in the layout.
    pub(super) fn apply<N: UnsignedNumber>(self, n: N) -> Result<N, Full> {
        match self {
            Change::Multiply(m) => n.checked_mul(m.into()).ok_or(Full::here()),
            Change::Plus(m) => n.checked_add(m.into()).ok_or(Full::here()),
            Change::PlusToken(_) => Ok(n),
        }
    }

    /// The change a rewrite of a number makes, if it is one.
    pub(super) fn of(rewrite: Rewrite) -> Option<Change> {
        match rewrite {
            Rewrite::Multiply(n) => Some(Change::Multiply(n)),
            Rewrite::Plus(n) => Some(Change::Plus(n)),
            Rewrite::PlusToken(token) | Rewrite::PlusTokenTo(_, token) => {
                Some(Change::PlusToken(token))
            }
            Rewrite::PlusAmount(_)
            | Rewrite::AtLeast(_)
            | Rewrite::None
            | Rewrite::ToZone(_)
            | Rewrite::ToZoneWithCounter(..)
            | Rewrite::ExileLinked
            | Rewrite::EntersTapped
            | Rewrite::EntersUntapped
            | Rewrite::WinFlips
            | Rewrite::EntersPrepared
            | Rewrite::BecomesDay
            | Rewrite::Sunburst
            | Rewrite::ForEach { .. }
            | Rewrite::Tribute(_)
            | Rewrite::LookAtHand(_)
            | Rewrite::MayAddCounter { .. }
            | Rewrite::EntersTappedUnlessFewLands(_)
            | Rewrite::EntersTappedUnlessYouControl(..)
            | Rewrite::EntersTappedUnlessPayLife(_)
            | Rewrite::EntersWithCounters(..)
            | Rewrite::MaySkipTurnToUntap
            | Rewrite::Instead
            | Rewrite::Also
            | Rewrite::Dredge(_)
            | Rewrite::Choose(..)
            | Rewrite::Madness
            | Rewrite::RevealAndShuffleIntoLibrary
            | Rewrite::DealtTo(_)
            | Rewrite::PreventAll
            | Rewrite::PreventAndAddCounters(_)
            | Rewrite::PreventAndMill(_)
            | Rewrite::EntersUnless { .. }
            | Rewrite::EntersAsForm(_)
            | Rewrite::EnterAsCopy { .. }
            | Rewrite::MayCreateCopiesOf(_) => None,
        }
    }
}

/// Where a replacement effect of a number comes from: the identity [CR 614.5] tracks as having
/// applied.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Origin<S, C> {
    /// A static ability of a permanent, by its place among that permanent's abilities.
    Ability(S, ObjectAbility),
    /// An effect that a resolved spell or ability of this card started, by its timestamp.
    Lasting(u16, C),
}

/// An effect that applies to the event now, and how it rewrites the number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Candidate<S, C> {
    pub from: Origin<S, C>,
    pub change: Change,
}

/// The scratch lists in [`replaced`] hold this many effects in `Small` and grow in `Large`.
pub(super) const MOST: usize = 16;

/// [`Origin`] in the layout `L`.
pub(super) type OriginIn<L> = Origin<<L as Layout>::Slot, <L as Layout>::Card>;

/// [`Candidate`] in the layout `L`.
pub(super) type CandidateIn<L> = Candidate<<L as Layout>::Slot, <L as Layout>::Card>;

pub(super) type Candidates<L> = <L as Layout>::Queue<Option<CandidateIn<L>>, MOST>;

/// The replacements that have applied to one event ([CR 614.5]).
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
pub(super) type Applied<L> = <L as Layout>::Queue<Option<OriginIn<L>>, MOST>;

/// [`tokens`] once some permanent replaces token creation: the loop of [CR 616.1]: "If two or
/// more replacement and/or prevention effects are attempting to modify the way an event affects
/// an object or player, the affected object's controller (or its owner if it has no controller)
/// or the affected player chooses one to apply". Each replacement applies at most once
/// ([CR 614.5]): "A replacement effect doesn't invoke itself repeatedly; it gets only one
/// opportunity to affect an event or any modified events that may replace that event." Once
/// chosen, the process repeats ([CR 616.1f]): "Once the chosen effect has been applied, this
/// process is repeated (taking into account only replacement or prevention effects that would
/// now be applicable) until there are no more left to apply." None of these is a
/// self-replacement effect or changes control, copies or turns a face (CR 616.1a to 616.1d),
/// so any may be chosen ([CR 616.1e]): "Any of the applicable replacement and/or prevention
/// effects may be chosen." An effect that adds a token applies once to the event, so never to
/// the token it added. `types` are the card types of the tokens of every kind, to which each token
/// added brings its own, so that an effect that asks for a type can apply after another has added
/// a token of it. `others` are the numbers of the tokens of further kinds that the same event
/// creates ([`tokens_of_kinds`]).
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
/// [CR 616.1e]: https://yawgatog.com/resources/magic-rules/#R6161e
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
#[cold]
#[inline(never)]
fn replaced<L: Layout>(
    game: &mut Game<'_, L>,
    mut p: Tokens<L>,
    mut types: Types,
    others: &mut [L::Count],
    added: &mut AddedTokens<L>,
) -> Result<L::Count, Full> {
    let mut applied = Applied::<L>::default();
    while !p.count.is_zero() {
        let found = candidates(game.state(), game.table(), p, types, applied.as_slice())?;
        let Some(c) = choose(
            game.state,
            game.table,
            game.sink,
            p.controller,
            found.as_slice(),
        )?
        else {
            break;
        };
        applied.push(Some(c.from))?;
        p.count = c.change.apply(p.count)?;
        match c.change {
            // "Twice that many of those tokens" doubles the tokens another effect added before.
            Change::Multiply(_) => {
                for count in others.iter_mut().chain(added.iter_mut().map(|(_, n)| n)) {
                    *count = c.change.apply(*count)?;
                }
            }
            Change::PlusToken(token) => {
                types = types.union(added_types::<L>(game.table(), token));
                added.push((token, L::Count::ONE));
            }
            Change::Plus(_) => {}
        }
    }
    Ok(p.count)
}

/// The static abilities that apply to `p`, whose tokens have the card types `types`, now and are
/// not among `applied`, in the order of the battlefield.
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: Tokens<L>,
    types: Types,
    applied: &[Option<OriginIn<L>>],
) -> Result<Candidates<L>, Full> {
    let mut found = Candidates::<L>::default();
    let pick = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Tokens { players, .. },
            rewrite,
        } if a.kind() == AbilityKind::Replacement
            && !matches!(rewrite, Rewrite::PlusTokenTo(of, _) if !of.intersects(types)) =>
        {
            Some((players, Change::of(rewrite)?))
        }
        _ => None,
    };
    for (slot, ability, a, (players, change)) in
        super::replacements(s, t, ReplacementKind::Tokens, pick)
    {
        if !crate::filter::is_for(&players, p.controller, s.controller(slot)) {
            continue;
        }
        let from = Origin::Ability(slot, ability);
        if applied.contains(&Some(from)) {
            continue;
        }
        crate::coverage::hit(a);
        found.push(Some(Candidate { from, change }))?;
    }
    Ok(found)
}

/// The effect of `found` to apply next, or none when none applies.
///
/// Multipliers alone commute with each other, and additions alone commute with each other, so
/// when every remaining effect is of the same kind any order produces the same count and the
/// first is taken without asking. When both a multiplier and an addition remain, the order
/// changes the final count, so `chooser` (the player who would control the tokens, or who
/// controls the permanent the counters are put on) chooses among one representative of each
/// distinct rewrite, by the permanent with the ability or the card whose resolved ability started
/// the effect. An effect whose card is in no public zone has nothing to be shown as. When that
/// leaves one effect to show, nothing is asked and the addition applies first, which gives the
/// larger number.
pub(super) fn choose<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    chooser: Seat,
    found: &[Option<CandidateIn<L>>],
) -> Result<Option<CandidateIn<L>>, Full> {
    let found = || found.iter().flatten().copied();
    let has_mul = found().any(|c| matches!(c.change, Change::Multiply(_)));
    let has_plus = found().any(|c| matches!(c.change, Change::Plus(_) | Change::PlusToken(_)));
    if !has_mul || !has_plus {
        return Ok(found().next());
    }
    let mut reps = <L::Queue<Option<(L::Slot, CandidateIn<L>)>, MOST>>::default();
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    let mut hidden = false;
    for c in found() {
        let shown = match c.from {
            Origin::Ability(slot, _) => slot,
            Origin::Lasting(_, card) => {
                let Some(slot) = super::damage::shown(s, t, card)? else {
                    hidden = true;
                    continue;
                };
                slot
            }
        };
        let same = reps
            .as_slice()
            .iter()
            .flatten()
            .any(|(slot, r)| r.change == c.change || *slot == shown);
        if !same {
            reps.push(Some((shown, c)))?;
            options.push(Opt::Object(shown))?;
        }
    }
    if options.len() <= 1 {
        let addition = found().find(|c| hidden && matches!(c.change, Change::Plus(_)));
        return Ok(addition.or_else(|| found().next()));
    }
    let d = Decision::options(
        chooser,
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Replace),
    );
    let c = super::answer(s, sink, &d)?;
    let chosen = d.candidates.option(c);
    Ok(reps
        .as_slice()
        .iter()
        .flatten()
        .find(|(slot, _)| chosen == Some(Opt::Object(*slot)))
        .or_else(|| reps.as_slice().iter().flatten().next())
        .map(|&(_, c)| c))
}

/// The permanent the `count` tokens an effect would create under `controller`'s control are
/// made copies of instead, if any: that of a permanent whose Aura says "you may instead create that many
/// tokens that are copies of enchanted permanent" and whose controller accepts ([CR 614.1a]):
/// "Effects that use the word 'instead' are replacement effects." Each applicable one is asked
/// in battlefield order, so the last accepted is what is made. One for "the first time you
/// would create one or more tokens each turn" applies only then, and declining it uses that
/// time up. None keeps the tokens the effect describes. Also notes that `controller` would have created tokens this turn.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[inline]
pub(crate) fn copies_instead<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    count: L::Count,
) -> Result<Option<L::Slot>, Full> {
    if count.is_zero() {
        return Ok(None);
    }
    let turn = Span::ThisTurn;
    let created = game
        .state
        .counted(game.table, Count::TokensCreated, turn, controller);
    let first = created.is_zero();
    game.state
        .count(game.table, Count::TokensCreated, controller)?;
    if !game
        .state()
        .replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Tokens))
    {
        return Ok(None);
    }
    offered_copies(game, controller, first)
}

#[cold]
#[inline(never)]
fn offered_copies<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    first: bool,
) -> Result<Option<L::Slot>, Full> {
    let mut copied = None;
    let (s, t) = (game.state(), game.table());
    let pick = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces:
                Replaced::Tokens {
                    players,
                    first_each_turn,
                },
            rewrite: Rewrite::MayCreateCopiesOf(vellum_card::Objects::AttachedTo),
        } if a.kind() == AbilityKind::Replacement => Some((players, first_each_turn)),
        _ => None,
    };
    let mut enchanted = <L::Queue<Option<L::Slot>, MOST>>::default();
    for (slot, _, a, (players, first_each_turn)) in
        super::replacements(s, t, ReplacementKind::Tokens, pick)
    {
        if (first_each_turn && !first)
            || !crate::filter::is_for(&players, controller, s.controller(slot))
            || s.controller(slot) != controller
        {
            continue;
        }
        if let Some(host) = s.object(slot).attached_to()
            && s.object(host).zone() == Zone::Battlefield
        {
            crate::coverage::hit(a);
            enchanted.push(Some(host))?;
        }
    }
    for &host in enchanted.as_slice().iter().flatten() {
        let mut prompt = Prompt::new(Purpose::May);
        prompt.places = [Place::Battlefield, Place::Battlefield];
        let mut list = <L::Queue<Opt<L>, OPTIONS>>::default();
        for option in [Opt::Yes, Opt::No] {
            list.push(option)?;
        }
        let d = Decision::options(controller, DecisionKind::YesNo, list, prompt)
            .about(Bitboard::single(host));
        let answered = super::answer(game.state, game.sink, &d)?;
        if d.candidates.option(answered) == Some(Opt::Yes) {
            copied = Some(host);
        }
    }
    Ok(copied)
}
