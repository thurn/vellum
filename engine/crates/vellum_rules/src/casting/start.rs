//! Casting spells ([CR 601](https://yawgatog.com/resources/magic-rules/#R601)) as an effect
//! allows: at once, while the effect resolves, or later, by a permission
//! ([CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013): "A player can begin to
//! cast a spell only if a rule or effect allows that player to cast it and no rule or effect
//! prohibits that player from casting it."). A permission is an entry of the Effects store
//! on the card (`vellum_kernel`'s contract, "Stores"), and its terms become entries on the
//! spell as it is cast.
//!
//! Implements: CR 608.2g

use vellum_card::{
    Amount, CastFace, CastSubstitute, CastTerms, Objects, OptionKind, PermitStatus, Players,
};
use vellum_kernel::reference::Spell;

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::continuous::{layers, rule_change};
use vellum_card::FaceIx;

use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, no_primitive};
use crate::keywords::madness::{self, Madness};
use crate::keywords::{flashback, miracle};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Cause, StackIx};
use crate::resolution::Resolution;
use crate::state::{
    Continuous, CostChange, Duration, Memo, MoveReplacement, ObjectRef, Pending, Permitted,
    SpendAs, State,
};
use crate::table::{Capability, GameTable};

use super::costs::{From, Only};
use super::legal::special::{face_down_casts, transformed_casts};
use super::legal::{Situation, cast_options, split_second};
use super::permit::{Beyond, allows_face, grant};
use super::steps;

mod any_number;
mod increase;
mod kind;
mod offered;
mod particular;
mod reduction;
mod revealed;

pub(crate) use any_number::cast_any_number_of_kind_free;
use any_number::offer_any_number;
pub(crate) use increase::increased_by_permission;
pub(crate) use offered::{Offered, offer_play_free};
pub(crate) use particular::harmonized;

/// Offers `player` one cast from `cards` during the resolution, with the option to decline.
/// Returns the slot of the spell cast, if any.
///
/// Under [CR 608.2g], "If an effect specifically instructs or allows a player to cast a
/// spell during resolution, they do so by following the steps in rules 601.2a-i, except no
/// player receives priority after it's cast."
///
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
///
/// # Errors
///
/// Returns [`Stop::Pause`] for an unanswered choice and [`Stop::Full`] at a capacity limit.
pub fn offer<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    cards: Bitboard<L::Slot>,
    player: Seat,
    free: bool,
) -> Result<Option<L::Slot>, Stop> {
    let terms = CastTerms {
        free,
        ..CastTerms::PLAIN
    };
    offer_spell(
        game,
        resolution,
        cards,
        player,
        terms,
        None,
        false,
        CastFace::Up,
        None,
        0,
    )
    .map(|taken| taken.map(|taken| taken.slot))
}

/// Offers `player` a cast of `card`, a card in exile, without paying its mana cost, if the
/// resulting spell's mana value is at most `most`, as discover and cascade do. Whether they cast
/// it is returned.
///
/// # Errors
///
/// Returns [`Stop::Pause`] for an unanswered choice and [`Stop::Full`] at a capacity limit.
pub(crate) fn offer_free_at_most<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    card: L::Slot,
    player: Seat,
    most: i64,
) -> Result<bool, Stop> {
    let cast = offer_spell(
        game,
        resolution,
        Bitboard::single(card),
        player,
        CastTerms::FREE,
        Some(most.saturating_add(1)),
        false,
        CastFace::Up,
        None,
        0,
    )?;
    Ok(cast.is_some())
}

/// Offers `player` a cast of one of `cards` without paying its mana cost, if the resulting
/// spell's mana value is less than `below`. The spell cast, if any.
///
/// See [CR 608.2g]: "If an effect specifically instructs or allows a player to cast a spell
/// during resolution, they do so by following the steps in rules 601.2a-i, except no player
/// receives priority after it's cast."
///
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
///
/// # Errors
///
/// Returns [`Stop::Pause`] for an unanswered choice and [`Stop::Full`] at a capacity limit.
pub(crate) fn offer_free_below<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    cards: Bitboard<L::Slot>,
    player: Seat,
    below: i64,
) -> Result<Bitboard<L::Slot>, Stop> {
    let cast = offer_spell(
        game,
        resolution,
        cards,
        player,
        CastTerms::FREE,
        Some(below),
        false,
        CastFace::Up,
        None,
        0,
    )?;
    Ok(cast.map_or(Bitboard::EMPTY, |spell| Bitboard::single(spell.slot)))
}

/// What a player did with an offer to cast one of several cards ([`offer_spell`]).
struct OfferTaken<L: Layout> {
    /// The card they chose.
    card: L::Slot,
    /// The spell cast: that card, or the copy of it. For a land played, the land.
    slot: L::Slot,
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face an option would cast"
)]
fn offer_spell<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    cards: Bitboard<L::Slot>,
    player: Seat,
    terms: CastTerms,
    below: Option<i64>,
    copy: bool,
    face: CastFace,
    instead: Option<CastSubstitute>,
    shared: u64,
) -> Result<Option<OfferTaken<L>>, Stop> {
    if cards.is_empty() {
        return Ok(None);
    }
    if let Some(lowered) = reduction::begin(game, resolution, player, &terms)? {
        let terms = CastTerms {
            costs_less: 0,
            ..terms
        };
        let taken = offer_spell(
            game, resolution, cards, player, terms, below, copy, face, instead, shared,
        )?;
        game.state.end_latest_rule(player, lowered);
        return Ok(taken);
    }
    // See [CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013): "A player can begin
    // to cast a spell only if a rule or effect allows that player to cast it". Which rule
    // changes are in force comes from the layer results, which the instructions before (an
    // exile with an object that a static ability reads, say) may have made stale, so they
    // are brought up to date before the options are found.
    layers::refresh(game.state, game.table, game.sink)?;
    let only = match instead {
        Some(CastSubstitute::DiscardACard) => Some(Only::Discard),
        None => only_cost(game.table, resolution),
    };
    // A substitute for the mana cost, such as counters for its mana value, is an alternative cost
    // (see CR 118.9a), so the cast pays no mana cost and X is 0 (see CR 107.3b).
    let terms = CastTerms {
        free: terms.free
            || instead.is_some()
            || terms.instead.is_some()
            || terms.counters_for_mana_value.is_some(),
        ..terms
    };
    let mut options = match face {
        CastFace::Up => offer_options(game.state, game.table, cards, player, terms, only)?,
        CastFace::DownTurnedUpWhenUsed => {
            face_down_offer_options(game.state, game.table, cards, player, terms)?
        }
        CastFace::Transformed => {
            transformed_offer_options(game.state, game.table, cards, player, terms)?
        }
        CastFace::Played => {
            let mut options = offer_options(game.state, game.table, cards, player, terms, only)?;
            let lands =
                super::land::playable_during_resolution(game.state, game.table, cards, player);
            for &slot in game.state.in_game_order(game.table, lands)?.iter() {
                let (s, t) = (&*game.state, game.table);
                super::land::face::offer_while_resolving(s, t, player, slot, &mut options)?;
            }
            options
        }
    };
    if let Some(kind) = terms.spell {
        kind::retain_kind(game.state, game.table, player, &mut options, *kind, shared);
    }
    if let Some(kind) = terms.counters_for_mana_value {
        let (s, t) = (&*game.state, game.table);
        options.retain(|&option| super::counters_for_mana::affordable(s, t, player, option, kind));
    }
    if let Some(below) = below {
        // See CR 702.85a: "if the resulting spell’s mana value is less than this spell’s mana
        // value." Each option names the face that would be on the stack. See CR 107.3b: "the
        // only legal choice for X is 0" when casting without paying its mana cost.
        options.retain(|option| {
            if let Opt::Cast { slot, face, .. } = *option {
                game.state.card_def(game.table, slot).is_some_and(|def| {
                    i64::try_from(def.face(face).cost.mana_value_with_x(0)).unwrap_or(i64::MAX)
                        < below
                })
            } else {
                // Playing a land casts no spell, so no mana value limits it (see CR 701.18b).
                matches!(
                    option,
                    Opt::Pass | Opt::PlayLand(_) | Opt::PlayLandFace { .. }
                )
            }
        });
    }
    super::mandatory::withdraw_pass(game, player, cards, terms, &mut options)?;
    let madness = match only {
        Some(Only::Option(OptionKind::Madness)) => Some(Madness::Printed),
        Some(Only::GivenMadness) => Some(Madness::Given),
        _ => None,
    };
    if let Some(madness) = madness
        && !madness::whether(game, resolution, &mut options, player, cards, madness)?
    {
        return Ok(None);
    }
    let question = Decision::options(
        player,
        DecisionKind::CastOffer,
        options,
        Prompt::new(offer_purpose(game.table, resolution.ability)),
    )
    .about(cards);
    let choice = resolution.answer_cast_step(game, &question)?;
    // "Play it" plays a land card (see CR 701.18b).
    let land = match question.candidates.option(choice) {
        Some(Opt::PlayLand(slot)) => Some((slot, None)),
        Some(Opt::PlayLandFace { slot, face }) => Some((slot, Some(face))),
        _ => None,
    };
    if let Some((slot, face)) = land {
        super::land::play_during_resolution(game, resolution, player, slot, face)?;
        return Ok(Some(OfferTaken { card: slot, slot }));
    }
    let Some(Opt::Cast {
        slot: card,
        face: cast_face,
        costs,
    }) = question.candidates.option(choice)
    else {
        return Ok(None);
    };
    // See CR 707.12: the copy "is created in the same zone the object is in and then cast".
    // The offer names the card, which the state the resolution replays from holds, and the copy
    // is made once it is chosen.
    let slot = if copy {
        game.state
            .make_card_copy(game.table, game.sink, card, player)?
    } else {
        card
    };
    let option = Opt::Cast {
        slot,
        face: cast_face,
        costs,
    };
    cast_during_resolution(game, resolution, player, option, terms)?;
    if face == CastFace::DownTurnedUpWhenUsed {
        // The permanent the spell becomes is turned face up as it is used, after what cast it
        // has gone: the spell remembers it, and passes it on as it resolves.
        game.state.remember(slot, Memo::TurnsUpWhenUsed)?;
    }
    Ok(Some(OfferTaken { card, slot }))
}

/// What an offer to cast is for: a copy of an encoded card (see CR 702.99a), or any other cast.
#[inline]
fn offer_purpose(t: &GameTable, ability: &vellum_card::Ability) -> Purpose {
    if t.can(Capability::HasCipher) && vellum_card::designations::casts_encoded(ability) {
        Purpose::CastEncodedCopy
    } else {
        Purpose::CastOffer
    }
}

/// The one alternative cost the resolving `ability` lets its card be cast for, if it is
/// miracle's or madness's triggered ability. Miracle's (see CR 702.94a): "you may cast it by
/// paying [cost] rather than its mana cost." Madness's (see CR 702.35a): "its owner may cast
/// it by paying [cost] rather than paying its mana cost."
#[inline]
fn only_cost<L: Layout>(t: &GameTable, resolution: &Resolution<'_, L>) -> Option<Only> {
    let ability = resolution.ability;
    if t.can(Capability::Miracle) && ability.is_miracle() {
        Some(
            miracle::given_cost(resolution)
                .map_or(Only::Option(OptionKind::Miracle), Only::GivenMiracle),
        )
    } else if t.can(Capability::CastResolutionTriggers) {
        madness::cast_by(ability).map(|madness| match madness {
            Madness::Printed => Only::Option(OptionKind::Madness),
            Madness::Given => Only::GivenMadness,
        })
    } else {
        None
    }
}

/// The options of a resolution's offer to cast a card (see CR 608.2g): not casting, then
/// each way of casting one of the cards.
fn offer_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    player: Seat,
    terms: CastTerms,
    only: Option<Only>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    out.push(Opt::Pass)?;
    // A spell with split second on the stack stops the cast (see CR 702.61a).
    if split_second::locks(s, t) {
        return Ok(out);
    }
    let now = Situation::offered(player, terms);
    let from = From::resolution(terms, only);
    cast_options::<L, true, false>(s, t, &now, cards, from, &mut out)?;
    now.complete()?;
    Ok(out)
}

/// The options of a resolution's offer to cast one of `cards` face down
/// ([`crate::card::CastFace::DownTurnedUpWhenUsed`]): not casting, then casting each card
/// face down.
fn face_down_offer_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    player: Seat,
    terms: CastTerms,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    out.push(Opt::Pass)?;
    // A spell with split second on the stack stops the cast (see CR 702.61a).
    if split_second::locks(s, t) {
        return Ok(out);
    }
    let now = Situation::of(player);
    let from = From::resolution(terms, None);
    face_down_casts::<L, true>(s, t, &now, cards, from, &mut out)?;
    now.complete()?;
    Ok(out)
}

/// The options of a resolution's offer to cast one of `cards` transformed
/// ([`crate::card::CastFace::Transformed`]): not casting, then casting each card with its back
/// face up.
#[cold]
#[inline(never)]
fn transformed_offer_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    player: Seat,
    terms: CastTerms,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    out.push(Opt::Pass)?;
    // A spell with split second on the stack stops the cast (see CR 702.61a).
    if split_second::locks(s, t) {
        return Ok(out);
    }
    let now = Situation::of(player);
    let from = From::resolution(terms, None);
    transformed_casts::<L, true>(s, t, &now, cards, from, &mut out)?;
    now.complete()?;
    Ok(out)
}

/// Appends the payable casts whose faces allow casting from the library while searching it
/// (see CR 608.2g). The search supplies the cards in the player's own library.
pub(crate) fn search_cast_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    library: Bitboard<L::Slot>,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    // A spell with split second on the stack stops the cast (see CR 702.61a).
    if split_second::locks(s, t) {
        return Ok(());
    }
    let now = Situation::of(player);
    let from = From::resolution(CastTerms::PLAIN, None);
    cast_options::<L, true, true>(s, t, &now, library, from, out)?;
    now.complete()
}

/// Performs a cast already chosen by the player during a resolution. At priority, the engine
/// commits the steps one at a time and the next step waits in [`Pending::Casting`]. Here that
/// same machine runs on the resolution's state, and every answer comes from its answer source.
/// A pause leaves the cast at its question in the replayed view. The committed state still
/// holds the original resolution and its record.
///
/// # Errors
///
/// Returns [`Stop::Pause`] for an unanswered choice and [`Stop::Full`] at a capacity limit.
///
/// # Panics
///
/// If `option` is not a legal cast.
pub fn cast_during_resolution<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    option: Opt<L>,
    terms: CastTerms,
) -> Result<(), Stop> {
    // The resolving entry still occupies its original place in the event stream. The
    // spell goes above it; all of its casting steps belong to that new entry.
    game.sink.enter(|entry| Cause::Player {
        player,
        entry: Some(StackIx::at(
            game.state.stack().len() + usize::from(entry.is_some()),
        )),
    });
    let cast = answer_steps(game, resolution, player, option, terms);
    game.sink.leave();
    cast
}

fn answer_steps<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    option: Opt<L>,
    terms: CastTerms,
) -> Result<(), Stop> {
    let offered = Offered {
        terms,
        source: resolution.entry.card(),
    };
    steps::begin_cast(
        game.state,
        game.table,
        game.sink,
        player,
        option,
        Some(&offered),
    )?;
    while let Pending::Casting(casting) = *game.state.pending() {
        let question = steps::decision(game.state, game.table, game.sink, &casting)?;
        let choice = resolution.answer_cast_step(game, &question)?;
        steps::perform(
            game.state,
            game.table,
            game.sink,
            casting,
            question.candidates.option(choice),
            question.candidates.object(choice),
        )?;
    }
    Ok(())
}

/// Lets the player cast the card while it stays in its zone, or until this turn ends.
/// The spell costs `extra` more, and with `exile` it is exiled if it would go to a graveyard.
pub fn allow<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    object: ObjectRef<L>,
    player: Seat,
    extra: u8,
    this_turn: bool,
    exile: bool,
) -> Result<(), Full> {
    let duration = if this_turn {
        Duration::EndOfTurn
    } else {
        Duration::Indefinite
    };
    let terms = CastTerms {
        costs_more: extra,
        exiled_instead: exile,
        ..CastTerms::PLAIN
    };
    grant(
        game,
        resolution,
        object,
        player,
        duration,
        terms,
        Beyond::default(),
    )
}

/// The permission that lets `player` cast the card in `slot`, if one does: an entry of the
/// Effects store on the card, or the flashback a static ability gives it ([`flashback::granted`]).
pub(crate) fn permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Option<Permitted<L>> {
    let turn = s.turn();
    let mut fitting = s.cast_permissions().filter(|p| {
        p.card.slot == slot
            && rule_change::may_use(s, t, player, p)
            && allows_face(s, t, &p.terms, slot, face)
            && p.terms.available_on(turn)
            && permission_met(s, t, p)
            && !super::exiled::prefers_printed(s, t, slot, face, p.terms)
    });
    let mut found = fitting.next();
    // The player would rather not use up a permission that allows so many cards.
    if found.is_some_and(|p| p.terms.limit().is_some()) {
        found = fitting.find(|p| p.terms.limit().is_none()).or(found);
    }
    match found {
        Some(p)
            if p.terms.is_flashback() && !p.terms.is_free()
                || matches!(
                    p.terms.status,
                    PermitStatus::Plotted | PermitStatus::Harmonized
                ) =>
        {
            particular::particular_permission(s, t, player, slot, face)
        }
        None if s.reaches_elsewhere() => flashback::granted(s, t, player, slot, face),
        found => found,
    }
}

/// Whether the permission's condition holds for the player it permits, asked each time the
/// card is offered ([`vellum_card::CastTerms::only_if`]). Every permission without one passes.
#[inline]
pub fn permission_met<L: Layout>(s: &State<L>, t: &GameTable, p: &Permitted<L>) -> bool {
    p.terms.status != PermitStatus::Conditional || conditional_permission_met(s, t, p)
}

#[cold]
#[inline(never)]
fn conditional_permission_met<L: Layout>(s: &State<L>, t: &GameTable, p: &Permitted<L>) -> bool {
    t.def(p.source).permit_condition().is_none_or(|condition| {
        crate::interpret::holds_for(s, t, p.card.slot, p.terms.player, condition)
    })
}

/// The status of the permission that lets `player` cast the card in `slot`, if it is a foretold
/// card's, which allows only its foretell cost (see [CR 702.143a]).
///
/// [CR 702.143a]: https://yawgatog.com/resources/magic-rules/#R702143a
#[cold]
#[inline(never)]
pub(crate) fn foretold<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Option<PermitStatus> {
    permission(s, t, player, slot, face)
        .map(|p| p.terms.status)
        .filter(|status| status.is_foretold())
}

/// Starts, on `spell`, the terms of the permission it was cast under: its
/// cost increase
/// ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "plus all additional
/// costs and cost increases"), with the generic mana paid rather than its mana cost, which
/// adds to the total alike, and the replacement of where it goes as it leaves the stack
/// (see [CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)). The permission was
/// about the card where it was and ended as it left
/// (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)); the spell is a new
/// object, and these end with it. If it was one of several permissions that allow a number of
/// spells between them, this is one of those spells.
pub(crate) fn begin_on_spell<L: Layout>(
    s: &mut State<L>,
    spell: Spell<L>,
    permission: Permitted<L>,
) -> Result<(), Full> {
    let Permitted { terms, source, .. } = permission;
    if let Some(limit) = terms.limit() {
        s.use_up_cast_limit(limit, None);
    }
    let bends = terms.waterbend();
    let generic = terms.generic() - bends;
    if generic > 0 {
        let cost = Continuous::Cost(spell, CostChange::Increase(generic));
        s.start_effect(source, cost, Duration::Indefinite)?;
    }
    if bends > 0 {
        let cost = Continuous::Cost(spell, CostChange::Waterbend(bends));
        s.start_effect(source, cost, Duration::Indefinite)?;
    }
    // "If you do, it enters tapped" (see CR 614.1c): the permanent the spell becomes reads this as
    // it enters. A copy of the spell was not cast this way and has no such entry.
    if terms.permanents_tapped() {
        let tapped = Continuous::Move(spell.into(), MoveReplacement::EntersTapped);
        s.start_effect(source, tapped, Duration::Indefinite)?;
    }
    begin_stated(s, spell, source, terms.spends, terms.replacement)
}

/// Starts, on `spell`, which mana can be spent to cast it, where `spends` says more than its cost,
/// and the replacement of where it goes as it leaves the stack.
fn begin_stated<L: Layout>(
    s: &mut State<L>,
    spell: Spell<L>,
    source: L::Card,
    spends: SpendAs,
    replacement: Option<MoveReplacement>,
) -> Result<(), Full> {
    if let Some(change) = spends.change() {
        let cost = Continuous::Cost(spell, change);
        s.start_effect(source, cost, Duration::Indefinite)?;
    }
    if let Some(replacement) = replacement {
        let goes = Continuous::Move(spell.into(), replacement);
        s.start_effect(source, goes, Duration::Indefinite)?;
    }
    Ok(())
}

/// [`Effect::MayCast`](vellum_card::Effect::MayCast) offers one cast. Its outcome is the
/// spell the player cast, if any: with `copy`, the copy of the card chosen. With `any_number` it
/// offers one after another ([`offer_any_number`]), and the outcome is every spell cast.
#[allow(clippy::too_many_arguments)]
pub(crate) fn may_cast_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    card: Objects,
    terms: CastTerms,
    free_below: Option<Amount>,
    copy: bool,
    face: CastFace,
    within_x: bool,
    any_number: bool,
    instead: Option<CastSubstitute>,
) -> Result<Outcome<L>, Stop> {
    if copy
        && matches!(card, Objects::TriggeredOn)
        && let Some(result) = revealed::offer(run, player, terms)?
    {
        return Ok(result);
    }
    let mut cards = run.scene().objects(card);
    let below = free_below
        .map(|amount| run.scene().value(amount))
        .transpose()?;
    let shared = (terms.spell).map_or(Ok(0), |kind| kind::compared_with(run, kind))?;
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    if within_x {
        cards = kind::within_spent(game.state, game.table, cards, resolution.entry.spent_on_x());
    }
    if any_number {
        let cast = offer_any_number(
            game, resolution, cards, player, terms, below, copy, face, shared, None,
        )?;
        return Ok(Outcome::acted_on(run.state(), cast));
    }
    let cast = offer_spell(
        game, resolution, cards, player, terms, below, copy, face, instead, shared,
    )?;
    Ok(cast.map_or(Outcome::NOTHING, |spell| {
        Outcome::acted_on(run.state(), Bitboard::single(spell.slot))
    }))
}

/// [`Effect::MayCastUpTo`](vellum_card::Effect::MayCastUpTo): [`may_cast_instruction`] of no
/// more than `max` of the cards, each cast free. The outcome is the spells cast.
///
/// See [CR 608.2g]: "If an effect specifically instructs or allows a player to cast a spell
/// during resolution, they do so by following the steps in rules 601.2a-i, except no player
/// receives priority after it's cast."
///
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
pub(crate) fn may_cast_up_to<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &vellum_card::Effect,
) -> Result<Outcome<L>, Stop> {
    let &vellum_card::Effect::MayCastUpTo {
        player,
        cards,
        terms,
        max,
    } = effect
    else {
        return Ok(Outcome::NOTHING);
    };
    let cards = run.scene().objects(cards);
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let cast = offer_any_number(
        game,
        resolution,
        cards,
        player,
        *terms,
        None,
        max.copy,
        CastFace::Up,
        0,
        Some(max),
    )?;
    let outcome = Outcome::acted_on(run.state(), cast);
    Ok(run.optional_taken(outcome)?)
}

/// [`Effect::PermitCast`](vellum_card::Effect::PermitCast): "[Player] may cast [cards]
/// [duration]" (see CR 601.3), on the stated terms. A permission addressed to the owners
/// of the affected cards grants each one permission for the cards they own. With `free_matching`
/// it is [`Effect::PermitCastFreeFor`](vellum_card::Effect::PermitCastFreeFor), which lets some
/// of the spells be cast free. The outcome is the cards.
pub(crate) fn permit_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    cards: Objects,
    duration: vellum_card::Duration,
    terms: CastTerms,
    free_matching: bool,
) -> Result<Outcome<L>, Full> {
    let their_owners = player == Players::OwnerOf(cards);
    let player = if their_owners {
        None
    } else {
        let Some(player) = run.one(player) else {
            return Ok(Outcome::NOTHING);
        };
        Some(player)
    };
    let cards = run.scene().objects(cards);
    let duration = match duration {
        // "For as long as you control this creature" (see CR 611.2b): the source holds the
        // permission, which ends as it leaves or changes control.
        vellum_card::Duration::WhileSource(_) => crate::continuous::lasting(duration, run.you()),
        vellum_card::Duration::EndOfTurn => Duration::EndOfTurn,
        vellum_card::Duration::UntilYourNextEndStep => {
            Duration::until_your_next_end_step(run.you())
        }
        vellum_card::Duration::UntilYourNextUpkeep => Duration::until_your_next_upkeep(run.you()),
        vellum_card::Duration::UntilNextEndStep => Duration::UntilNextEndStep,
        vellum_card::Duration::EndOfYourNextTurn => Duration::end_of_your_next_turn(run.you()),
        // "Until your next turn, players may play cards they exiled this way": "you" is the
        // controller of the ability, whoever the player permitted is (see CR 109.5).
        vellum_card::Duration::UntilYourNextTurn => Duration::until_your_next_turn(run.you()),
        // "They may play those cards until the end of their next turn": the player permitted.
        vellum_card::Duration::EndOfTheirNextTurn => {
            Duration::end_of_your_next_turn(player.unwrap_or_else(|| run.you()))
        }
        vellum_card::Duration::Indefinite => Duration::Indefinite,
        vellum_card::Duration::UntilAnotherExiledWithThis => Duration::UntilAnotherExiled,
        vellum_card::Duration::WhileControlled
        | vellum_card::Duration::WhileAttached
        | vellum_card::Duration::WhileAffectedHas(_)
        | vellum_card::Duration::WhileAffectedTapped
        | vellum_card::Duration::WhileAffectedMatches(_)
        | vellum_card::Duration::UntilTurnedFaceDown
        | vellum_card::Duration::WhileAnyCarriedExiled
        | vellum_card::Duration::UntilThisCardCastFromExile
        | vellum_card::Duration::WhileAttachedToIt(_)
        | vellum_card::Duration::ControllersNextCombat
        | vellum_card::Duration::ThatCombat
        | vellum_card::Duration::UntilTheirNextTurn(_)
        | vellum_card::Duration::WhileMonarch(_)
        | vellum_card::Duration::DuringTheirNextTurn
        | vellum_card::Duration::EndOfCombat => no_primitive(&duration),
    };
    permit_cards(run, player, cards, duration, terms, free_matching)?;
    Ok(Outcome::acted_on(run.state(), cards))
}

/// Lets `player`, or with none the owner of each, cast the cards of `cards` on the stated
/// terms (see CR 601.3), and with `free_matching` some spells free as well
/// ([`vellum_kernel::state::Permission::free`]). A token, or a copy of a spell, is no card
/// and gets no permission.
pub(crate) fn permit_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Option<Seat>,
    cards: Bitboard<L::Slot>,
    duration: Duration,
    terms: CastTerms,
    free_matching: bool,
) -> Result<(), Full> {
    // "You may cast an instant or sorcery spell from among those exiled cards": the permissions
    // of all the cards share one limit.
    let limit = (terms.max_casts)
        .map(|most| run.state().new_cast_limit(most))
        .transpose()?;
    let beyond = Beyond {
        free_matching,
        limit,
    };
    for &slot in run.in_game_order(cards)?.iter() {
        if run.state().card_behind(slot).is_none() {
            continue;
        }
        let player = player
            .or_else(|| run.state().object(slot).owner())
            .unwrap_or_else(|| run.taker());
        // See CR 701.18b: "To play a card means to play that card as a land or to cast that card
        // as a spell, whichever is appropriate." The permission records whether it plays a land.
        let card = run.state().object_ref(slot);
        let (game, resolution) = run.resolving();
        grant(game, resolution, card, player, duration, terms, beyond)?;
    }
    Ok(())
}
