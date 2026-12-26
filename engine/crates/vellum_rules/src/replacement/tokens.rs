//! Token creation proposed before the tokens are made, and the replacement effects that
//! modify how many tokens an effect creates ([CR 616.1]).
//!
//! Implements: none. Applies the parent module's replacement rules to token creation.
//!
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161

use vellum_card::prompt::{Place, Purpose};
use vellum_card::{AddedToken, CardDef, Players, Prompt, Span, Subtype, Types};
use vellum_kernel::subtypes::GameSubtypes;
use vellum_kernel::{CardId as _, Number, UnsignedNumber};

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
use crate::zones::tokens::predefined;

/// Token creation proposed before the tokens are made: the proposal that replacement effects
/// of token creation rewrite ([`tokens`]).
#[derive(Clone, Copy)]
pub(crate) struct Tokens<'a, L: Layout> {
    pub controller: Seat,
    pub count: L::Count,
    /// What the tokens are.
    pub what: &'a Copiable<L>,
    /// The permanent they are made copies of instead ([`copies_instead`]), if any.
    pub copied: Option<L::Slot>,
    /// True when an effect creates the tokens ("If an effect would create one or more
    /// tokens...").
    pub by_effect: bool,
}

/// The tokens of other kinds that replacement effects create beside those an effect creates
/// ([`Rewrite::PlusToken`], [`Rewrite::PlusTokenTo`]), and how many of each. A list that is empty without allocating, as
/// it is in every game without such an effect.
pub(crate) type AddedTokens<L> = Vec<(AddedToken, <L as Layout>::Count)>;

/// What the tokens of one kind are, as a replacement effect may ask ([`Asked`]): their card types
/// and subtypes.
#[derive(Clone, Copy)]
struct TokenKind {
    types: Types,
    subtypes: GameSubtypes,
}

impl TokenKind {
    const NONE: TokenKind = TokenKind {
        types: Types::NONE,
        subtypes: GameSubtypes::NONE,
    };

    fn of<L: Layout>(t: &GameTable, what: &Copiable<L>) -> TokenKind {
        TokenKind {
            types: what.types(t),
            subtypes: what.excepted_subtypes(t),
        }
    }

    fn union(self, other: TokenKind) -> TokenKind {
        TokenKind {
            types: self.types.union(other.types),
            subtypes: self.subtypes.union(other.subtypes),
        }
    }

    fn is(self, t: &GameTable, asked: Asked) -> bool {
        match asked {
            Asked::Types(types) => self.types.intersects(types),
            Asked::Subtype(subtype) => self.subtypes.contains(t.subtypes(), subtype),
        }
    }
}

/// The tokens a replacement effect is about, where it isn't about every token.
#[derive(Clone, Copy)]
enum Asked {
    /// Those with one of these card types: "one or more artifact tokens".
    Types(Types),
    /// Those with this subtype: "one or more Treasure tokens".
    Subtype(Subtype),
}

/// Whether an effect may replace token creation: a static ability of a permanent on the
/// battlefield, or an effect that a resolved spell or ability started
/// ([`State::lasting_replacements`]). Two ANDs in a game with neither.
#[inline]
fn may_replace_tokens<L: Layout>(s: &State<L>) -> bool {
    s.replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Tokens))
        || s.has_lasting_replacements()
}

/// Applies the replacement effects of token creation to `proposal` and returns the number of
/// tokens to create, and the token its player chose to create that many of instead, if one
/// ([`Rewrite::MayCreateInstead`]). The tokens of other kinds to create with them are put in `added`.
///
/// Gated on [`may_replace_tokens`]: while nothing replaces token creation, the proposal's count
/// is returned.
///
/// [`Full`] if the rewritten number does not fit in the layout, if the layout's scratch lists
/// fill, or if a choice of order stops the run ([`super::answer`]).
#[inline]
pub(crate) fn tokens<L: Layout>(
    game: &mut Game<'_, L>,
    proposal: Tokens<'_, L>,
    added: &mut AddedTokens<L>,
) -> Result<(L::Count, Option<&'static CardDef>), Full> {
    if !may_replace_tokens(game.state()) {
        return Ok((proposal.count, None));
    }
    if !proposal.by_effect || proposal.count.is_zero() {
        return Ok((proposal.count, None));
    }
    let copied = copied_kind(game, proposal.copied);
    let first = (
        proposal.count,
        TokenKind::of(game.table, proposal.what).union(copied),
    );
    let mut kinds = [first];
    let shown = shown(game, proposal.what, proposal.copied);
    let instead = replaced(game, proposal.controller, &mut kinds, shown, added)?;
    Ok((kinds[0].0, instead))
}

/// The game index of the card whose face the tokens an effect would create have: `what`, or the
/// permanent in `copied` that they are made copies of instead.
fn shown<L: Layout>(game: &Game<'_, L>, what: &Copiable<L>, copied: Option<L::Slot>) -> usize {
    let (card, _) = match copied {
        Some(host) => game.state().copiable(host).record(game.table()),
        None => what.record(game.table()),
    };
    card.index()
}

/// The types and subtypes of the permanent in `copied`, which tokens are made copies of instead of what an
/// effect says ([`copies_instead`]). The player may apply that replacement before one that asks
/// for the tokens' types (see CR 616.1f), so it counts tokens with those of either.
fn copied_kind<L: Layout>(game: &Game<'_, L>, copied: Option<L::Slot>) -> TokenKind {
    copied.map_or(TokenKind::NONE, |host| {
        TokenKind::of(game.table(), &game.state().copiable(host))
    })
}

/// [`tokens`] for tokens of several `kinds` that an effect creates together under `controller`'s
/// control, `counts` of each and all of them copies of the permanent `copied` instead, if any: one event, to which each replacement effect applies once
/// ([CR 614.5]): "it gets only one opportunity to affect an event". One that multiplies the
/// number applies to every kind, and one that adds a token adds it once, to the first kind if it
/// is one of those tokens. One that multiplies tokens of some types applies to the kinds with one
/// of them. No count is zero. Returns the one token that all of them are instead, if the player
/// chose one ([`Rewrite::MayCreateInstead`]).
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
pub(crate) fn tokens_of_kinds<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    kinds: &[(Copiable<L>, L::Count, L::Count)],
    copied: Option<L::Slot>,
    counts: &mut [L::Count],
    added: &mut AddedTokens<L>,
) -> Result<Option<&'static CardDef>, Full> {
    if !may_replace_tokens(game.state()) {
        return Ok(None);
    }
    let Some((what, ..)) = kinds.first() else {
        return Ok(None);
    };
    let shown = shown(game, what, copied);
    let copied = copied_kind(game, copied);
    let t = game.table();
    let mut changed: Vec<_> = (kinds.iter())
        .map(|&(what, count, _)| (count, TokenKind::of(t, &what).union(copied)))
        .collect();
    let instead = replaced(game, controller, &mut changed, shown, added)?;
    for (count, (to, _)) in counts.iter_mut().zip(changed) {
        *count = to;
    }
    Ok(instead)
}

/// Whether every replacement effect of token creation on the battlefield multiplies the
/// number, as "twice that many of those tokens are created instead" does: then several events
/// that each create tokens may be applied as one event creating their sum, since each
/// multiplier applies once to every event ([CR 614.5]): "A replacement effect doesn't invoke
/// itself repeatedly; it gets only one opportunity to affect an event". A product of multipliers
/// applied to the sum is the sum of it applied to each, for a multiplier of tokens of some types
/// too, since the tokens summed are of one kind. An addition ("those tokens plus an
/// additional one") applies once per event, so it would add less to the sum, and a rewrite of
/// another kind is not read here. The effects that resolved spells and abilities start
/// ([`State::lasting_replacements`]) need no look, since the check of a card definition lets them
/// only multiply tokens.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
pub(crate) fn only_multiplied<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let pick = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces:
                Replaced::Tokens { .. }
                | Replaced::TokensOfSubtype { .. }
                | Replaced::TokensOfSubtypes(_),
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
    /// Transform the source and set its controller's life total. Which source matters
    /// even if two replacements give the same number.
    TransformAndSetLife(u8),
    /// Multiplies by N the counts of the tokens with one of these types
    /// ([`Replacement::multiplies_tokens_of`]).
    MultiplyOf(u8, Types),
    /// Adds N to the count.
    Plus(u8),
    /// Takes N from the count, which stops at zero ([`Rewrite::Minus`]), as compleated does from
    /// loyalty counters ([`Rewrite::Compleated`]).
    Minus(u8),
    /// Halves the count, rounded down ([`Rewrite::HalveRoundedDown`]).
    Halve,
    /// Makes the count one ([`Rewrite::OneThenChangeRule`]).
    One,
    /// Adds a token of another kind beside those counted ([`Rewrite::PlusToken`],
    /// [`Rewrite::PlusTokenTo`]).
    PlusToken(AddedToken),
    /// Adds that many of a token of another kind beside every token counted
    /// ([`Rewrite::PlusTokenEach`]).
    PlusEach(AddedToken),
    /// Makes that many of each of these tokens instead of the tokens with one of these
    /// subtypes ([`Rewrite::ReplaceWithTokens`]).
    Replace(&'static [Subtype], &'static [AddedToken]),
    /// Offers that many of one of these tokens instead of all of them
    /// ([`Rewrite::MayCreateInstead`]).
    Instead(&'static [AddedToken]),
}

impl Change {
    /// `n` rewritten, or [`Full`] when the result does not fit in the layout.
    pub(super) fn apply<N: UnsignedNumber>(self, n: N) -> Result<N, Full> {
        match self {
            Change::Multiply(m) | Change::MultiplyOf(m, _) => {
                n.checked_mul(m.into()).ok_or(Full::here())
            }
            Change::Plus(m) => n.checked_add(m.into()).ok_or(Full::here()),
            Change::Minus(m) => Ok(n.saturating_sub(m.into())),
            Change::Halve => N::try_from_u64(n.to_u64() / 2).ok_or(Full::here()),
            Change::One => Ok(N::ONE),
            Change::TransformAndSetLife(_)
            | Change::PlusToken(_)
            | Change::PlusEach(_)
            | Change::Replace(..)
            | Change::Instead(_) => Ok(n),
        }
    }

    /// The change a rewrite of a number makes, if it is one.
    pub(super) fn of(rewrite: Rewrite) -> Option<Change> {
        match rewrite {
            Rewrite::Multiply(n) => Some(Change::Multiply(n)),
            Rewrite::Plus(n) => Some(Change::Plus(n)),
            Rewrite::HalveRoundedDown => Some(Change::Halve),
            Rewrite::Minus(n) => Some(Change::Minus(n)),
            Rewrite::OneThenChangeRule => Some(Change::One),
            Rewrite::PlusToken(token) | Rewrite::PlusTokenTo(_, token) => {
                Some(Change::PlusToken(token))
            }
            Rewrite::MayCreateInstead(tokens) => Some(Change::Instead(tokens)),
            Rewrite::PlusTokenEach(token) => Some(Change::PlusEach(token)),
            Rewrite::PlusAmount(_)
            | Rewrite::AtLeast(_)
            | Rewrite::None
            | Rewrite::ToZone(_)
            | Rewrite::ToZoneWithCounter(..)
            | Rewrite::ExileLinked
            | Rewrite::EntersTapped
            | Rewrite::EntersUntapped
            | Rewrite::WinFlips
            | Rewrite::ExtraDieIgnoreLowest
            | Rewrite::AttachToChosenPlayer
            | Rewrite::BecomeCopyOf { .. }
            // Read with the subtypes it replaces ([`counted`]).
            | Rewrite::ReplaceWithTokens(_)
            | Rewrite::EntersWithChoiceOfCounters(_)
            | Rewrite::ScryFirst(_)
            | Rewrite::NoteLifeTotal
            | Rewrite::TransformAndSetLifeOrLose(_)
            | Rewrite::EntersPrepared
            | Rewrite::BecomesDay
            | Rewrite::Sunburst
            | Rewrite::Compleated
            | Rewrite::ForEach { .. }
            | Rewrite::Tribute(_)
            | Rewrite::EntersUnderChosenOpponent
            | Rewrite::ChoosePermanent { .. }
            | Rewrite::PutCounterOnControlled { .. }
            | Rewrite::LookAtHand(_)
            | Rewrite::MayAddCounter { .. }
            | Rewrite::EntersTappedUnlessFewLands(_)
            | Rewrite::EntersTappedUnlessYouControl(..)
            | Rewrite::RevealOrControlCounter { .. }
            | Rewrite::EntersTappedUnlessRevealOrControl(_)
            | Rewrite::EntersTappedUnlessReveal(_)
            | Rewrite::ReturnToBattlefield
            | Rewrite::EntersTappedUnlessPayLife(_)
            | Rewrite::EntersWithCounters(..)
            | Rewrite::MaySkipTurnToUntap
            | Rewrite::RemoveCounterToUntap(_)
            | Rewrite::Instead
            | Rewrite::Also
            | Rewrite::Dredge(_)
            | Rewrite::Choose(..)
            | Rewrite::ChooseRandomNumber { .. }
            | Rewrite::Madness
            | Rewrite::RevealAndShuffleIntoLibrary
            | Rewrite::DealtTo(_)
            | Rewrite::PreventAll
            | Rewrite::PreventAndAddCounters(_)
            | Rewrite::PreventAndPutCounter(_)
            | Rewrite::PreventAndRemoveOneCounter(_)
            | Rewrite::PreventAndRemoveCounters(..)
            | Rewrite::PreventAndTrigger(_)
            | Rewrite::PreventAndMill(_)
            | Rewrite::PreventAndMillTimes { .. }
            | Rewrite::PreventAndBothDrawHalf
            | Rewrite::LeaveOneLoyalty
            | Rewrite::Prevent(_)
            | Rewrite::EnterAsCopyOf(_)
            | Rewrite::DamageLifeFloor(_)
            | Rewrite::AsCounters(_)
            | Rewrite::SearchTop(_)
            | Rewrite::EntersUnless { .. }
            | Rewrite::EntersAsForm(_)
            | Rewrite::EnterAsCopy { .. }
            | Rewrite::EnterAsCopyWithCounter { .. }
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
/// the token it added. `kinds` are the number and the types of the tokens of each kind that the
/// event creates, and `shown` the game index of the card that the first of them is.
///
/// A player who chooses another token to create instead ([`Rewrite::MayCreateInstead`]) creates
/// it in place of all of them, those another effect added before included. It is returned, and
/// the numbers in `kinds` are then all of that token.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
/// [CR 616.1e]: https://yawgatog.com/resources/magic-rules/#R6161e
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
#[cold]
#[inline(never)]
fn replaced<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    kinds: &mut [(L::Count, TokenKind)],
    mut shown: usize,
    added: &mut AddedTokens<L>,
) -> Result<Option<&'static CardDef>, Full> {
    let kind_added =
        |t: &GameTable, token: AddedToken| TokenKind::of(t, &predefined::<L>(t, token.0));
    let mut applied = Applied::<L>::default();
    let mut instead = None;
    while !added.is_empty() || kinds.iter().any(|(n, _)| !n.is_zero()) {
        let t = game.table();
        let creates = |of: Asked| {
            (kinds.iter()).any(|(n, kind)| !n.is_zero() && kind.is(t, of))
                || (added.iter()).any(|&(token, _)| kind_added(t, token).is(t, of))
        };
        let found = candidates(game.state(), t, controller, &creates, applied.as_slice())?;
        let Some(c) = choose(
            game.state,
            game.table,
            game.sink,
            controller,
            found.as_slice(),
        )?
        else {
            break;
        };
        applied.push(Some(c.from))?;
        match c.change {
            // "Twice that many of those tokens" doubles the tokens another effect added before.
            Change::Multiply(_) => {
                let counts = kinds.iter_mut().map(|(n, _)| n);
                for count in counts.chain(added.iter_mut().map(|(_, n)| n)) {
                    *count = c.change.apply(*count)?;
                }
            }
            Change::MultiplyOf(_, of) => {
                for (count, kind) in kinds.iter_mut() {
                    if kind.types.intersects(of) {
                        *count = c.change.apply(*count)?;
                    }
                }
                for (token, count) in added.iter_mut() {
                    if kind_added(game.table, *token).types.intersects(of) {
                        *count = c.change.apply(*count)?;
                    }
                }
            }
            Change::PlusToken(token) => added.push((token, L::Count::ONE)),
            Change::PlusEach(token) => {
                let counts = kinds.iter().map(|&(n, _)| n);
                let total = sum::<L>(counts.chain(added.iter().map(|&(_, n)| n)))?;
                add::<L>(added, token, total)?;
            }
            // "Instead create one of each": each token with one of the subtypes, those another
            // effect added among them, becomes one of each of the tokens.
            Change::Replace(subtypes, tokens) => {
                let t = game.table;
                let replaced =
                    |kind: TokenKind| (subtypes.iter()).any(|&s| kind.is(t, Asked::Subtype(s)));
                let mut total = L::Count::ZERO;
                for (count, kind) in kinds.iter_mut() {
                    if replaced(*kind) {
                        total = total.checked_add(*count).ok_or(Full::here())?;
                        *count = L::Count::ZERO;
                    }
                }
                let beside = std::mem::take(added);
                for (token, count) in beside {
                    if replaced(kind_added(t, token)) {
                        total = total.checked_add(count).ok_or(Full::here())?;
                    } else {
                        add::<L>(added, token, count)?;
                    }
                }
                for &token in tokens {
                    add::<L>(added, token, total)?;
                }
            }
            Change::Instead(offered) => {
                let Some(token) = chosen_instead(game, controller, offered, shown)? else {
                    continue;
                };
                let what = predefined::<L>(game.table, token);
                (instead, shown) = (Some(token), what.record(game.table).0.index());
                for (_, kind) in kinds.iter_mut() {
                    *kind = TokenKind::of(game.table, &what);
                }
                if let Some((first, _)) = kinds.first_mut() {
                    for (_, n) in added.drain(..) {
                        *first = first.checked_add(n).ok_or(Full::here())?;
                    }
                }
            }
            // "Those tokens plus an additional one": one of the first kind.
            Change::Plus(_) => {
                if let Some((first, _)) = kinds.first_mut() {
                    *first = c.change.apply(*first)?;
                }
            }
            // No effect creates fewer tokens, or one in place of several.
            Change::Minus(_) | Change::Halve | Change::One | Change::TransformAndSetLife(_) => {}
        }
    }
    Ok(instead)
}

/// The sum of `counts`.
fn sum<L: Layout>(counts: impl Iterator<Item = L::Count>) -> Result<L::Count, Full> {
    let mut counts = counts;
    counts.try_fold(L::Count::ZERO, |total, n| {
        total.checked_add(n).ok_or(Full::here())
    })
}

/// Adds `count` of `token` to the tokens that effects add, with those of it already there.
fn add<L: Layout>(
    added: &mut AddedTokens<L>,
    token: AddedToken,
    count: L::Count,
) -> Result<(), Full> {
    match added.iter_mut().find(|(t, _)| *t == token) {
        Some((_, n)) => *n = n.checked_add(count).ok_or(Full::here())?,
        None => added.push((token, count)),
    }
    Ok(())
}

/// The token of `offered` that `player` creates instead of those an effect would create, or none
/// where they keep those (see [CR 614.1a]): "Effects that use the word “instead” are replacement
/// effects." The first option, 0, keeps them: it stands for all of them where there are several
/// kinds, and shows the card at the game index `shown`. The others are the numbers the game table
/// gives the tokens.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
fn chosen_instead<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    offered: &'static [AddedToken],
    shown: usize,
) -> Result<Option<&'static CardDef>, Full> {
    let t = game.table;
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Number(L::Count::ZERO))?;
    for token in offered {
        let number = (t.token_choice_number(token.0)).expect("the table numbers what cards offer");
        options.push(Opt::Number(number.into()))?;
    }
    let shown = u16::try_from(shown).map_err(|_| Full::here())?;
    let prompt = Prompt::new(Purpose::CreateTokenKind).most(shown);
    let d = Decision::options(player, DecisionKind::Mode, options, prompt);
    let chosen = super::answer(game.state, game.sink, &d)?;
    Ok(match d.candidates.option(chosen) {
        Some(Opt::Number(n)) if !n.is_zero() => t
            .token_choice::<L::Card>(n.to_u8_saturating())
            .map(|(_, token)| token),
        _ => None,
    })
}

/// Whose tokens a replacement effect of token creation applies to and what it does to their
/// number, or none for one that does not apply. `creates` says whether some of the tokens are of
/// those an effect asks for.
fn counted(r: &Replacement, creates: &dyn Fn(Asked) -> bool) -> Option<(Players, Change)> {
    // "One or more Treasure tokens", those another effect added among them.
    if let Replaced::TokensOfSubtype { players, subtype } = r.replaces {
        return creates(Asked::Subtype(subtype))
            .then(|| Change::of(r.rewrite))
            .flatten()
            .map(|change| (players, change));
    }
    // "If you would create a Clue, Food, or Treasure token": "you" are its controller.
    if let (Replaced::TokensOfSubtypes(subtypes), Rewrite::ReplaceWithTokens(tokens)) =
        (r.replaces, r.rewrite)
    {
        return (subtypes.iter().any(|&s| creates(Asked::Subtype(s))))
            .then_some((Players::You, Change::Replace(subtypes, tokens)));
    }
    let Replaced::Tokens { players, of, .. } = r.replaces else {
        return None;
    };
    // "One or more artifact tokens", of which the event may have none.
    if matches!(r.rewrite, Rewrite::PlusTokenTo(of, _) if !creates(Asked::Types(of))) {
        return None;
    }
    let change = match (Change::of(r.rewrite)?, of) {
        (Change::Multiply(_), Some(types)) if !creates(Asked::Types(types)) => return None,
        (Change::Multiply(n), Some(types)) => Change::MultiplyOf(n, types),
        (change, _) => change,
    };
    Some((players, change))
}

/// The static abilities that apply now to tokens created under `controller`'s control, in the
/// order of the battlefield, and then the effects that resolved spells and abilities started, in
/// the order they began, less those among `applied`. `creates` says whether some of the tokens are
/// of those an effect asks for.
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    creates: &dyn Fn(Asked) -> bool,
    applied: &[Option<OriginIn<L>>],
) -> Result<Candidates<L>, Full> {
    let mut found = Candidates::<L>::default();
    let pick = |_, a: &Ability, r: &Replacement| {
        (a.kind() == AbilityKind::Replacement)
            .then(|| counted(r, creates))
            .flatten()
    };
    for (slot, ability, a, (players, change)) in
        super::replacements(s, t, ReplacementKind::Tokens, pick)
    {
        if !crate::filter::is_for(&players, controller, s.controller(slot)) {
            continue;
        }
        let from = Origin::Ability(slot, ability);
        if applied.contains(&Some(from)) {
            continue;
        }
        crate::coverage::hit(a);
        found.push(Some(Candidate { from, change }))?;
    }
    // "Until end of turn, if one or more tokens would be created under your control": "you" is the
    // player who controlled the ability, whatever has become of its source. Two of them are two
    // effects, each of which applies once (CR 614.5).
    for at in s.lasting_replacements() {
        let from = Origin::Lasting(at.timestamp, at.source);
        let Some((players, change)) =
            super::lasting::replacement_of(t, &at).and_then(|r| counted(r, creates))
        else {
            continue;
        };
        if crate::filter::is_for(&players, controller, at.player) && !applied.contains(&Some(from))
        {
            found.push(Some(Candidate { from, change }))?;
        }
    }
    Ok(found)
}

/// The effect of `found` to apply next, or none when none applies.
///
/// Multipliers alone commute with each other, and additions alone commute with each other, so when
/// every remaining effect is of the same kind any order produces the same count and the first is
/// taken without asking. When both a multiplier and an addition or a subtraction remain, the order
/// changes the final count, so `chooser` (the player who would control the tokens, or who controls
/// the permanent the counters are put on) chooses among one representative of each distinct
/// rewrite, and so where one counter replaces them all, or half of them, rounded down, do, beside
/// any other change, by the permanent with the ability or the card whose resolved ability started
/// the effect. An effect whose card is in no public zone has nothing to be shown as. When that
/// leaves one effect to show, nothing is asked and the addition applies first, which gives the
/// larger number.
///
/// An offer to create other tokens instead ([`Change::Instead`]) gives the same result in any
/// order with effects that change only the number, so it is made first, without asking for an
/// order. An effect that adds a token of its own, or multiplies tokens of some types, gives
/// another result before it than after it, so the order is asked.
pub(super) fn choose<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    chooser: Seat,
    found: &[Option<CandidateIn<L>>],
) -> Result<Option<CandidateIn<L>>, Full> {
    choose_ordered(s, t, sink, chooser, found, false)
}

/// [`choose`], where `ordered` says that the order of an addition and a subtraction matters.
pub(super) fn choose_ordered<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    chooser: Seat,
    found: &[Option<CandidateIn<L>>],
    ordered: bool,
) -> Result<Option<CandidateIn<L>>, Full> {
    let found = || found.iter().flatten().copied();
    let other_tokens = found().find(|c| matches!(c.change, Change::Instead(_)));
    // Tokens added or replaced "that many" times give another count beside any change but
    // themselves and a multiplier of every token.
    let by_count =
        |c: CandidateIn<L>| matches!(c.change, Change::PlusEach(_) | Change::Replace(..));
    let reordered = found().any(|a| {
        by_count(a)
            && found().any(|b| b.change != a.change && !matches!(b.change, Change::Multiply(_)))
    });
    let by_kind = |c: CandidateIn<L>| {
        by_count(c) || matches!(c.change, Change::PlusToken(_) | Change::MultiplyOf(..))
    };
    let ordered = ordered || (other_tokens.is_some() && found().any(by_kind));
    if other_tokens.is_some() && !ordered {
        return Ok(other_tokens);
    }
    let has_mul = found().any(|c| matches!(c.change, Change::Multiply(_) | Change::MultiplyOf(..)));
    let has_plus = found().any(|c| {
        matches!(
            c.change,
            Change::Plus(_) | Change::Minus(_) | Change::PlusToken(_)
        )
    });
    let all = |change| found().filter(|c| c.change == change).count();
    // Half of half is the same in any order, and half of anything else changed is not.
    let alike = |n| n == 0 || n == found().count();
    let transforms = found().any(|c| matches!(c.change, Change::TransformAndSetLife(_)));
    if !ordered
        && !reordered
        && !transforms
        && (!has_mul || !has_plus)
        && alike(all(Change::One))
        && alike(all(Change::Halve))
    {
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
        let same = reps.as_slice().iter().flatten().any(|(slot, r)| {
            *slot == shown
                || (r.change == c.change && !matches!(c.change, Change::TransformAndSetLife(_)))
        });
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
                    ..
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
