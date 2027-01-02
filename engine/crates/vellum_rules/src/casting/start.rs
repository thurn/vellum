//! Casting spells ([CR 601](https://yawgatog.com/resources/magic-rules/#R601)) as an effect
//! allows: at once, while the effect resolves, or later, by a permission
//! ([CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013): "A player can begin to
//! cast a spell only if a rule or effect allows that player to cast it and no rule or effect
//! prohibits that player from casting it."). A permission is an entry of the Effects store
//! on the card (`vellum_kernel`'s contract, "Stores"), and its terms become entries on the
//! spell as it is cast.
//!
//! Implements: CR 608.2g

use kind::Limit;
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
use crate::interpret::{Outcome, Run};
use crate::keywords::madness::{self, Madness};
use crate::keywords::{flashback, miracle};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Cause, StackIx};
use crate::resolution::Resolution;
use crate::state::{
    CastReplacement, Continuous, CostChange, Duration, Memo, MoveReplacement, ObjectRef, Permitted,
    SpendAs, State,
};
use crate::table::{Capability, GameTable};

use super::costs::{From, Only};
use super::legal::special::{face_down_casts, transformed_casts};
use super::legal::{Situation, cast_options, split_second};
use super::permit::{Beyond, allows_face, grant};
use super::targets::random::cost_awaits_draw;

mod any_number;
mod departed;
mod increase;
mod kind;
mod limited_free;
mod offered;
mod paradigm;
mod particular;
mod permit_instruction;
mod reduction;
mod revealed;

pub(crate) use permit_instruction::{permit_cards, permit_instruction};

pub(crate) use any_number::{cast_any_number_of_kind_free, offer_any_number};
pub(crate) use increase::{affinity_by_permission, increased_by_permission};
pub(super) use limited_free::limited_free;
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

/// Offers `player` a cast of one of `cards` without paying its mana cost. The spell cast, if any.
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
pub(crate) fn offer_free<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    cards: Bitboard<L::Slot>,
    player: Seat,
) -> Result<Bitboard<L::Slot>, Stop> {
    let cast = offer_spell(
        game,
        resolution,
        cards,
        player,
        CastTerms::FREE,
        None,
        false,
        CastFace::Up,
        None,
        0,
    )?;
    Ok(cast.map_or(Bitboard::EMPTY, |spell| Bitboard::single(spell.slot)))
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

#[allow(clippy::too_many_arguments)]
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
    if let Some(held) = reduction::begin(game, resolution, player, &terms)? {
        let terms = CastTerms {
            costs_less: 0,
            surcharge: None,
            mana_only_from_lands: false,
            ..terms
        };
        let taken = offer_spell(
            game, resolution, cards, player, terms, below, copy, face, instead, shared,
        )?;
        game.state.end_latest_rule(player, held);
        return Ok(taken);
    }
    // See [CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013): "A player can begin
    // to cast a spell only if a rule or effect allows that player to cast it". Which rule
    // changes are in force comes from the layer results, which the instructions before (an
    // exile with an object that a static ability reads, say) may have made stale, so they
    // are brought up to date before the options are found.
    layers::refresh(game.state, game.table, game.sink)?;
    let cards = if instead == Some(CastSubstitute::SuspendCost) {
        kind::with_suspend_cost(game.state, game.table, cards)
    } else {
        cards
    };
    let only = match instead {
        Some(CastSubstitute::DiscardACard) => Some(Only::Discard),
        Some(CastSubstitute::SuspendCost) => {
            let number = (game.table.keyed_grants().suspend()).expect("the table lists its grant");
            Some(Only::GivenSuspend(number))
        }
        None => only_cost(game.table, resolution),
    };
    // A substitute for the mana cost, such as counters for its mana value, is an alternative cost
    // (see CR 118.9a), so the cast pays no mana cost and X is 0 (see CR 107.3b).
    let terms = CastTerms {
        free: terms.free
            || instead == Some(CastSubstitute::DiscardACard)
            || terms.instead.is_some()
            || terms.counters_for_mana_value.is_some()
            || terms.pay_life_mana_value,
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
        // only legal choice for X is 0" when casting without paying its mana cost, unless the text
        // of the spell defines X (see CR 107.3c).
        options.retain(|option| {
            if let Opt::Cast { slot, how } = *option {
                let face = how.face();
                game.state.card_def(game.table, slot).is_some_and(|def| {
                    let face = def.face(face);
                    let settled = super::costs::defined_x::settled(
                        game.state, game.table, player, slot, face,
                    );
                    kind::mana_value_below(settled.as_ref().unwrap_or(face), below)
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
    if matches!(
        only,
        Some(Only::Option(OptionKind::Madness) | Only::GivenMadness)
    ) && !madness::whether(game, resolution, &mut options, player, cards)?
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
    let Some(Opt::Cast { slot: card, how }) = question.candidates.option(choice) else {
        return Ok(None);
    };
    let (cast_face, costs) = how.parts();
    // See CR 707.12: the copy "is created in the same zone the object is in and then cast".
    // The offer names the card, which the state the resolution replays from holds, and the copy
    // is made once it is chosen.
    let slot = if copy {
        game.state
            .make_card_copy(game.table, game.sink, card, player)?
    } else {
        card
    };
    let option = Opt::cast(slot, cast_face, costs);
    let limit = Limit {
        below,
        kind: terms.spell,
        shared,
    };
    if !cast_within(game, resolution, player, option, terms, limit)? {
        return Ok(None);
    }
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
/// Returns whether the spell was cast. A cast that its caster could not pay for in the end, one
/// with assist or with a target drawn at random, is undone (see [CR 734.1]), and then the game is
/// as it was before: this state is the replayed one, so a copy of it taken here reverses
/// everything, whatever zone the card was in and whatever permission let it be cast.
///
/// [CR 734.1]: https://yawgatog.com/resources/magic-rules/#R7341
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
) -> Result<bool, Stop> {
    cast_within(game, resolution, player, option, terms, Limit::NONE)
}

/// [`cast_during_resolution`] of a spell that an offer limits.
fn cast_within<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    option: Opt<L>,
    terms: CastTerms,
    limit: Limit,
) -> Result<bool, Stop> {
    let Opt::Cast { slot, how } = option else {
        unreachable!("a cast option");
    };
    let face = how.face();
    let undoable = super::assist::may_undo(game.state, game.table, player, slot, face)
        || cost_awaits_draw(game.state, game.table, option);
    let before = undoable.then(|| (Box::new(game.state.clone()), game.sink.len()));
    // The resolving entry still occupies its original place in the event stream. The
    // spell goes above it; all of its casting steps belong to that new entry.
    game.sink.enter(|entry| Cause::Player {
        player,
        entry: Some(StackIx::at(
            game.state.stack().len() + usize::from(entry.is_some()),
        )),
    });
    // What the player pays to cast it is a cost of that spell, which the resolving one doesn't cause.
    let resolving_for = game.sink.resolving_for.take();
    let cast = offered::answer_steps(game, resolution, player, option, terms, limit);
    game.sink.resolving_for = resolving_for;
    game.sink.leave();
    cast?;
    // Nothing takes a spell off the stack while it is being cast but undoing the cast.
    if let Some((state, events)) = before
        && game.state.object(slot).zone() != crate::state::Zone::Stack
    {
        *game.state = *state;
        game.sink.truncate(events);
        return Ok(false);
    }
    Ok(true)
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
/// None where the player would cast it under something else that lets them, for less than any
/// permission on the card ([`increase::avoided`]).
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
    let found = match found {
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
    };
    match found {
        Some(p) if p.terms.increase > 0 => increase::avoided(s, t, player, slot, face, p),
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
    // "If you do, it has affinity for artifacts."
    if terms.status == PermitStatus::WithAffinity {
        let affinity = Continuous::Cost(spell, CostChange::Affinity);
        s.start_effect(source, affinity, Duration::Indefinite)?;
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
    replacement: Option<CastReplacement>,
) -> Result<(), Full> {
    if let Some(change) = spends.change() {
        let cost = Continuous::Cost(spell, change);
        s.start_effect(source, cost, Duration::Indefinite)?;
    }
    if let Some(replacement) = replacement {
        let goes = Continuous::Move(spell.into(), replacement.into());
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
    if copy
        && matches!(card, Objects::Carried)
        && let Some(result) = paradigm::offer(run, player, terms)?
    {
        return Ok(result);
    }
    let mut cards = run.scene().objects(card);
    let below = free_below
        .map(|amount| run.scene().value(amount))
        .transpose()?;
    let shared = (terms.spell).map_or(Ok(0), |kind| kind::compared_with(run, kind))?;
    // See [CR 607.3](https://yawgatog.com/resources/magic-rules/#R6073): the ability "performs
    // that action on each exiled card". "The exiled card's owner may cast that card" asks each
    // owner of one, in turn order.
    if terms.each_card && player == Players::OwnerOf(card) {
        let mut cast = Bitboard::EMPTY;
        let owners: Vec<Seat> = run.in_turn_order(player).collect();
        for owner in owners {
            let (game, resolution) = run.resolving();
            let owned = cards.filter(|slot| game.state.object(slot).owner() == Some(owner));
            let spells = offer_any_number(
                game, resolution, owned, owner, terms, below, copy, face, shared, None,
            )?;
            cast |= spells;
        }
        return Ok(Outcome::acted_on(run.state(), cast));
    }
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    if copy && matches!(card, Objects::This) && cards.is_empty() {
        return departed::offer(run, player, terms, below, face, within_x, instead, shared);
    }
    let (game, resolution) = run.resolving();
    if within_x {
        cards = kind::within_spent(game.state, game.table, cards, resolution.entry.spent_on_x());
    }
    if any_number || terms.each_card {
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
