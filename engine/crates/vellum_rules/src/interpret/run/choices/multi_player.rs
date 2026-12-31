//! Choices made across several players as an instruction resolves:
//! [`ChoiceEffect::DistinctByOpponents`], [`ChoiceEffect::EachChoosesOwn`],
//! [`ChoiceEffect::EachChoosesUnchosenOfOthers`], [`ChoiceEffect::ChooseAcrossPlayers`],
//! [`ChoiceEffect::DiscardOrSacrifice`], and [`ChoiceEffect::TemptWithTokens`].
//!
//! Implements: none. APNAP choice order, discard, sacrifice, and token rules belong to their owning modules.

use vellum_card::{Amount, Arrival, CardDef, Filter, Objects, Players, Prompt, Purpose};
use vellum_kernel::Number as _;
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::event::Event;

use crate::PlayerSet;
use crate::ids::Seat;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::payment::give_up;
use crate::continuous::rule_change;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// "Starting with the next opponent in turn order, each opponent chooses a [matching] card in
/// your graveyard that hasn't been chosen", or of the cards `among` names, such as revealed ones.
/// Opponents with no remaining matching card are skipped. The outcome is every card chosen, for
/// the next instruction to move together.
#[cold]
#[inline(never)]
pub(super) fn distinct_by_opponents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Option<Objects>,
    filter: &'static Filter,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let opponents = run.state().opponents_of(you);
    if opponents.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let first = run.state().next_player(you);
    let cards = match among {
        Some(objects) => run.scene().objects(objects),
        None => run.state().zone(ZoneKey::Of(you, Zone::Graveyard)),
    };
    let candidates = run.scene().passing(run.state().only_cards(cards), *filter);
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let mut chosen = Bitboard::EMPTY;
    for opponent in run.state().players_in_turn_order_from(first, opponents) {
        let left = candidates & !chosen;
        if left.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(*filter, |resolution| {
            choices::pick(game, resolution, opponent, left, prompt)
        })?;
        chosen.insert(picked);
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "Each [player] chooses a [among] they control." The players of each of `groups` choose in turn
/// order, one group after the other, against the same game (see CR 101.4, see CR 608.2d). Players
/// with no matching permanent are skipped. The outcome is every permanent chosen, for the next
/// instruction to act on together.
#[cold]
#[inline(never)]
pub(super) fn each_chooses_own<L: Layout>(
    run: &mut Run<'_, '_, L>,
    groups: &[Players],
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let permanents = run.state().permanents().slots();
    let candidates = run.scene().passing(permanents, among);
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let mut chosen = Bitboard::EMPTY;
    for &players in groups {
        for player in run.in_turn_order(players) {
            let theirs = candidates.filter(|slot| run.state().controller(slot) == player);
            if theirs.is_empty() {
                continue;
            }
            let (game, resolution) = run.resolving();
            let picked = resolution.described_by(among, |resolution| {
                choices::pick(game, resolution, player, theirs, prompt)
            })?;
            chosen.insert(picked);
            // Every player learns the choice before the next is made (see CR 101.4).
            let source_controller = run.resolution().entry.controller();
            let game = run.game();
            game.sink.note(Event::PermanentAffected {
                object: game.state.object_ref(picked),
                controller: player,
                source_controller,
                impact: None,
            });
        }
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "Choose a [filter] permanent you don't control, then each other player chooses a [filter]
/// permanent they don't control that hasn't been chosen this way." You choose first, then the
/// other players in turn order from the active player, each knowing the choices before theirs
/// (see CR 101.4, see CR 608.2d). A player with nothing left to choose is skipped. The outcome is
/// every permanent chosen.
#[cold]
#[inline(never)]
pub(super) fn each_chooses_unchosen_of_others<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let permanents = run.state().permanents().slots();
    let candidates = run.scene().passing(permanents, filter);
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let mut others = run.state().players();
    others.remove(you);
    let active = run.state().turn().active();
    let order: Vec<_> = core::iter::once(you)
        .chain(run.state().players_in_turn_order_from(active, others))
        .collect();
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let mut chosen = Bitboard::EMPTY;
    for player in order {
        if !run.state().players().contains(player) {
            continue;
        }
        let left = (candidates & !chosen).filter(|slot| run.state().controller(slot) != player);
        if left.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(filter, |resolution| {
            choices::pick(game, resolution, player, left, prompt)
        })?;
        // One token of a stack of them is chosen, and the rest stay choosable.
        let picked = crate::zones::tokens::stack::split_one(game.state, game.sink, picked)?;
        chosen.insert(picked);
        let source_controller = run.resolution().entry.controller();
        let game = run.game();
        game.sink.note(Event::PermanentAffected {
            object: game.state.object_ref(picked),
            controller: player,
            source_controller,
            impact: None,
        });
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "Starting with you, each player may choose a [filter] permanent." Players choose in turn
/// order against the same game (see CR 101.4, see CR 608.2d), may decline, and may choose a
/// permanent already chosen by another player. Skips prompting everyone if no permanent matches.
/// The outcome is the union of all chosen permanents.
#[cold]
#[inline(never)]
pub(super) fn each_may_choose_permanent<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let permanents = run.state().permanents().slots();
    let mut candidates = run.scene().passing(permanents, filter);
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let players = run.state().players();
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let mut chosen = Bitboard::EMPTY;
    for player in run.state().players_in_turn_order_from(you, players) {
        let (game, resolution) = run.resolving();
        if let Some(picked) = resolution.described_by(filter, |resolution| {
            choices::pick_or_end(game, resolution, player, candidates, prompt)
        })? {
            // If `pick_or_end` split a stacked token into a new slot, keep that slot in
            // `candidates` so later players can choose the same permanent again.
            candidates.insert(picked);
            chosen.insert(picked);
        }
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "[Players] each discard a card or sacrifice a permanent." Each participant chooses in turn
/// order against the same game (see CR 101.4), with no decline option while they have a legal
/// choice. Then all chosen cards are discarded and all chosen permanents are sacrificed together.
/// The outcome is every card that reached a graveyard this way.
#[cold]
#[inline(never)]
pub(super) fn discard_or_sacrifice<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    with_you: bool,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let you = run.you();
    let mut who = run.scene().players(players);
    if with_you && run.state().players().contains(you) {
        who.insert(you);
    }
    let active = run.state().turn().active();
    let prompt = Prompt::new(Purpose::SacrificeOrDiscard).most(1);
    let mut chosen = Bitboard::EMPTY;
    for player in run.state().players_in_turn_order_from(active, who) {
        if !run.state().players().contains(player) {
            continue;
        }
        let state = run.state();
        let table = run.scene().t;
        let mut candidates = Bitboard::EMPTY;
        if !rule_change::cant_cause_discard(state, table, player, you) {
            candidates |= state.only_cards(state.zone(ZoneKey::Of(player, Zone::Hand)));
        }
        if !rule_change::cant_cause_sacrifice(state, table, player, you) {
            let controlled = state
                .in_zone(Zone::Battlefield)
                .filter(|slot| state.controller(slot) == player);
            candidates |= run.sacrificable(controlled);
        }
        if candidates.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let slot = choices::pick_shown(game, resolution, player, candidates, prompt)?;
        chosen.insert(slot);
    }
    run.noting_discards(|run| {
        run.game().sink.together();
        let given = give_up(run, chosen);
        run.game().sink.apart();
        given?;
        let in_graveyard = run
            .state()
            .only_cards(chosen)
            .filter(|slot| run.state().object(slot).zone() == Zone::Graveyard);
        Ok(Outcome::acted_on(run.state(), in_graveyard))
    })
}

/// "Each opponent may create [count] [token] tokens. For each opponent who does, create [count]
/// [token] tokens" (see CR 608.2c). Each opponent chooses in turn order starting with the next
/// player after you (per Tempting offer rulings). Accepting opponents create their tokens
/// simultaneously, then you create a separate batch for each acceptance (see CR 701.7a).
#[cold]
#[inline(never)]
pub(super) fn tempt_with_tokens<L: Layout>(
    run: &mut Run<'_, '_, L>,
    token: &'static CardDef,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let Some((accepted, mut created)) = offer_tokens(run, token, count)? else {
        return Ok(Outcome::NOTHING);
    };
    for _ in 0..accepted {
        created |= crate::zones::tokens::create_instruction(
            run,
            Players::You,
            token,
            count,
            Arrival::NONE,
        )?
        .objects;
    }
    Ok(Outcome::acted_on(run.state(), created))
}

/// [`tempt_with_tokens`] with your tokens for every acceptance created at once (see CR 608.2c).
#[cold]
#[inline(never)]
pub(super) fn offer_tokens_together<L: Layout>(
    run: &mut Run<'_, '_, L>,
    token: &'static CardDef,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let Some((accepted, mut created)) = offer_tokens(run, token, count)? else {
        return Ok(Outcome::NOTHING);
    };
    // The count was fixed as the offer was made; a product past `u8` saturates.
    let each = run.scene().amount(count)?.to_u32_saturating();
    let total = u8::try_from(each.saturating_mul(u32::from(accepted))).unwrap_or(u8::MAX);
    created |= crate::zones::tokens::create_instruction(
        run,
        Players::You,
        token,
        Amount::Fixed(total),
        Arrival::NONE,
    )?
    .objects;
    Ok(Outcome::acted_on(run.state(), created))
}

/// How many opponents accepted an offer, and the tokens they made.
type Accepted<L> = (u8, Bitboard<<L as Layout>::Slot>);

/// Offers each opponent the tokens in turn order and creates those accepted at once. The number
/// of acceptances and the tokens they made, or `None` where nobody accepted.
fn offer_tokens<L: Layout>(
    run: &mut Run<'_, '_, L>,
    token: &'static CardDef,
    count: Amount,
) -> Result<Option<Accepted<L>>, Stop> {
    let n = run.scene().amount(count)?;
    if n.is_zero() {
        // Creating zero tokens does nothing (see CR 107.1c), so skip asking opponents.
        return Ok(None);
    }
    let you = run.you();
    let opponents = run.state().opponents_of(you);
    if opponents.is_empty() {
        return Ok(None);
    }
    let first = run.state().next_player(you);
    let mut accepted = Vec::new();
    for opponent in run.state().players_in_turn_order_from(first, opponents) {
        let (game, resolution) = run.resolving();
        if choices::yes_no(
            game,
            resolution,
            opponent,
            Prompt::new(Purpose::May),
            Bitboard::EMPTY,
        )? {
            accepted.push((PlayerSet::only(opponent), 1));
        }
    }
    if accepted.is_empty() {
        return Ok(None);
    }
    let created = crate::zones::tokens::create_by_each(run, &accepted, token, count)?.objects;
    Ok(Some((
        u8::try_from(accepted.len()).unwrap_or(u8::MAX),
        created,
    )))
}

/// "Each player may tap any number of untapped white creatures they control. For each creature
/// tapped this way, that player chooses up to two Plains." Each player in turn order taps, then
/// chooses, knowing what was chosen before (see CR 101.4). Tapping is no {T} cost, so a creature
/// that came under its player's control this turn may be tapped. A permanent chosen by an
/// earlier player isn't offered again, since a second choice of it changes nothing. The outcome
/// is every permanent chosen.
#[cold]
#[inline(never)]
pub(super) fn choose_across<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    tap: Filter,
    each: u8,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let game = run.game();
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        let permanents = run.state().permanents().slots();
        let own = run.scene().passing(permanents, tap).filter(|slot| {
            let s = run.state();
            s.controller(slot) == player && !s.object(slot).is_tapped()
        });
        let tapped = pick_any(run, player, (Purpose::TapAnyNumber, tap), own, u32::MAX)?;
        let mut count = 0u32;
        for &slot in &tapped.one_per_stack().sorted(|slot| slot) {
            let game = run.game();
            let object = game.state.object_ref(slot);
            if let Some(permanent) = game.state.permanent(object) {
                crate::replacement::event::tap_together_by(
                    game.state,
                    game.table,
                    game.sink,
                    permanent,
                    Some(player),
                )?;
                count += 1;
            }
        }
        let permanents = run.state().permanents().slots();
        // One chosen already is saved whoever chooses it again, and one of several alike would
        // otherwise stand for the rest (see §7.2 of the engine architecture).
        let candidates = run.scene().passing(permanents, among) & !chosen;
        let most = count.saturating_mul(u32::from(each));
        let picked = pick_any(run, player, (Purpose::Choose, among), candidates, most)?;
        let source_controller = run.resolution().entry.controller();
        for &slot in &picked.one_per_stack().sorted(|slot| slot) {
            // Every player learns the choice before the next is made (see CR 101.4).
            let game = run.game();
            game.sink.note(Event::PermanentAffected {
                object: game.state.object_ref(slot),
                controller: player,
                source_controller,
                impact: None,
            });
        }
        chosen |= picked;
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// `player` chooses up to `most` of `candidates`, one pick at a time, or ends. One of a stack of
/// like tokens is split from it, which leaves the rest to choose.
fn pick_any<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    (purpose, described): (Purpose, Filter),
    candidates: Bitboard<L::Slot>,
    most: u32,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut left = candidates;
    let mut picked = Bitboard::EMPTY;
    loop {
        let taken = run.state().each_token(picked).count();
        if taken >= u64::from(most) || left.is_empty() {
            break;
        }
        let rest = u16::try_from(u64::from(most) - taken).unwrap_or(u16::MAX);
        let prompt = Prompt::new(purpose).most(rest);
        let (game, resolution) = run.resolving();
        let answer = resolution.described_by(described, |resolution| {
            choices::pick_or_end(game, resolution, player, left, prompt)
        })?;
        let Some(slot) = answer else {
            break;
        };
        let game = run.game();
        let one = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
        picked.insert(one);
        // What is left of a split stack stays a candidate.
        if one == slot {
            left.remove(slot);
        }
    }
    Ok(picked)
}
