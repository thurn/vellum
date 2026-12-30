//! Replacement effects of how many cards a player mills, how much life a player gains or loses,
//! how a player's coins come up, how many times a player proliferates, how many cards a player
//! surveils and who scries before a permanent explores.
//!
//! Implements: none. Applies replacement effects to milling, life totals, coins, proliferating and exploring.

use vellum_card::{Ability, Filter, ObjectAbility, Players, Replaced, Replacement, Rewrite, Span};
use vellum_kernel::Number;

use crate::continuous::{layers, rule_change};
use crate::departed::explorer_matches;
use crate::filter::is_for;
use crate::fixed::Full;
use crate::game::Game;
use crate::game::radiation::LifeLossCause;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::ReplacementKind;
use crate::state::{Count, ObjectRef, State};
use crate::table::GameTable;

use super::tokens::{self, Candidate, Candidates, Change, Origin, OriginIn};

mod scried;
pub(crate) use scried::scry_count;

/// The number of cards `player` mills where an instruction, a cost or dredge would have them
/// mill `n` ([`Replacement::mills_plus`], [`Replacement::multiplies_milling`]). Each effect
/// applies once to each player an instruction has mill (see [CR 614.5]): "A replacement effect
/// doesn't invoke itself repeatedly; it gets only one opportunity to affect an event". Where all
/// of them add, their order changes nothing. Milling no cards is no event for one to replace (see [CR 614.7]): "If a
/// replacement effect would replace an event, but that event never happens, the replacement
/// effect simply doesn’t do anything." One AND in a game with no such card.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
/// [CR 614.7]: https://yawgatog.com/resources/magic-rules/#R6147
#[inline]
pub(crate) fn cards_milled<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    n: L::Count,
) -> Result<L::Count, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Mill) || n.is_zero() {
        return Ok(n);
    }
    if (game.table.replaces_any()).replaces(ReplacementKind::MillTimes) {
        return milled_in_order(game, player, n);
    }
    let pick = |r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Mill(players),
            rewrite: Rewrite::Plus(more),
        } => Some((players, more)),
        _ => None,
    };
    changed(game, player, ReplacementKind::Mill, pick, n, |n, more| {
        n.checked_add(more.into())
    })
}

/// [`cards_milled`] in a game with a card that multiplies how many cards are milled. Where one
/// effect multiplies and another adds, the player milling chooses which applies first
/// ([CR 616.1], [`tokens::choose`]): "the affected player chooses one to apply".
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
#[cold]
#[inline(never)]
fn milled_in_order<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    n: L::Count,
) -> Result<L::Count, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let mut cards = n.to_i64();
    let mut applied = tokens::Applied::<L>::default();
    loop {
        let found = mill_changes(game.state(), game.table, player, applied.as_slice())?;
        let Some(next) =
            tokens::choose(game.state, game.table, game.sink, player, found.as_slice())?
        else {
            return L::Count::try_from_i64(cards).ok_or_else(Full::here);
        };
        applied.push(Some(next.from))?;
        cards = match next.change {
            Change::Multiply(times) => cards.checked_mul(times.into()),
            Change::Plus(more) => cards.checked_add(more.into()),
            Change::Minus(_)
            | Change::Halve
            | Change::One
            | Change::MultiplyOf(..)
            | Change::PlusToken(_)
            | Change::PlusEach(_)
            | Change::Replace(..)
            | Change::Instead(_)
            | Change::CreateInstead(..)
            | Change::TransformAndSetLife(_)
            | Change::DrawInstead
            | Change::LoseThatMuchLife
            | Change::GainNoLife
            | Change::GainThatMuchLife => {
                unreachable!("the card table admits no other change of milling")
            }
        }
        .ok_or_else(Full::here)?;
    }
}

/// The effects on the battlefield that change how many cards `player` mills and are not among
/// `applied`, in the order of the battlefield.
fn mill_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    applied: &[Option<OriginIn<L>>],
) -> Result<Candidates<L>, Full> {
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Mill(players),
            rewrite,
        } if is_for(&players, player, s.controller(slot)) => Change::of(rewrite),
        _ => None,
    };
    let mut found = Candidates::<L>::default();
    for (slot, ability, a, change) in super::replacements(s, t, ReplacementKind::Mill, pick) {
        let from = Origin::Ability(slot, ability);
        if !applied.contains(&Some(from)) {
            crate::coverage::hit(a);
            found.push(Some(Candidate { from, change }))?;
        }
    }
    Ok(found)
}

/// Whether some effect multiplies how many cards `player` mills while another adds to it, so that
/// they would choose the order ([`cards_milled`]).
#[cold]
#[inline(never)]
pub(super) fn mill_order_matters<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let has = |wanted: fn(Rewrite) -> bool| {
        super::replacements(s, t, ReplacementKind::Mill, |slot, _, r| {
            matches!(r.replaces, Replaced::Mill(players)
                if wanted(r.rewrite) && is_for(&players, player, s.controller(slot)))
            .then_some(())
        })
        .next()
        .is_some()
    };
    has(|rewrite| matches!(rewrite, Rewrite::Multiply(_)))
        && has(|rewrite| matches!(rewrite, Rewrite::Plus(_)))
}

/// An ability of a permanent that applied to an event before, as the sink keeps it
/// ([`crate::replacement::event::Sink::applied`]).
pub(crate) type AppliedBefore<L> = (ObjectRef<L>, ObjectAbility);

/// What remains of a proposed life gain after replacement effects apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LifeGain<L: Layout> {
    /// The player still gains this much life.
    Gain(L::Life),
    /// A replacement effect ([`Rewrite::LoseThatMuchLife`]) turned the gain into losing this much
    /// life instead (see [CR 614.6]): "If an event is replaced, it never happens."
    ///
    /// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
    Lose(L::Life),
    /// A replacement effect ([`Rewrite::DrawInstead`]) turned the gain into drawing this many cards
    /// instead. The ability is recorded as applied while they are drawn, as a gain that replaces one
    /// of those draws is a modified event (see CR 614.5).
    Draw(L::Life, AppliedBefore<L>),
    /// A replacement effect ([`Rewrite::GainNoLife`]) had the player gain no life instead, so there is
    /// no life gain event (see CR 119.10).
    Nothing,
}

/// The life `player` gains where something would have them gain `amount`, as `events` separate
/// gains of equal size at once ([`Replacement::multiplies_life_gained`],
/// [`Replacement::plus_life_gained`], [`Replacement::lose_instead_of_gain`]). Each source that
/// would have a player gain life is an event of its own, damage dealt by a source with lifelink
/// among them (see [CR 119.10]): "Such abilities are treated as though they are written, “If a
/// source would cause [a player] to gain life, . . . .” If a player gains 0 life, no life gain
/// event would occur, and these effects won’t apply."
///
/// [CR 119.10]: https://yawgatog.com/resources/magic-rules/#R11910
#[inline]
pub(crate) fn life_gained<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
    events: L::Count,
) -> Result<LifeGain<L>, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::LifeGain) || amount <= L::Life::ZERO {
        return Ok(LifeGain::Gain(amount));
    }
    gained(game, player, amount, events)
}

/// [`life_gained`] in a game with a card that replaces life gains. Each effect applies once to
/// each event ([CR 614.5]): "A replacement effect doesn't invoke itself repeatedly; it gets only
/// one opportunity to affect an event", so an effect that adds adds once for each of `events`.
/// Where one multiplies and another adds, or one replaces the gain with life loss
/// or drawing ([`Rewrite::LoseThatMuchLife`], [`Rewrite::DrawInstead`]), the player gaining the life chooses which applies first
/// ([CR 616.1], [`tokens::choose`]). Once a gain is replaced so, it is no longer a
/// life gain event, so no remaining life-gain replacement applies to it (see [CR 614.6]). The
/// events of one call are alike, so one order serves all of them.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
#[cold]
#[inline(never)]
fn gained<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
    events: L::Count,
) -> Result<LifeGain<L>, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let mut life = amount.to_i64();
    let mut applied = tokens::Applied::<L>::default();
    loop {
        let done = (applied.as_slice(), game.sink.applied.as_slice());
        let own = game.sink.resolving_for == Some(player);
        let found = gain_changes(game.state(), game.table, player, own, done)?;
        // Whatever changes how much life is gained first, none is. Only an effect that has something
        // else happen gives the player a choice.
        let changes = || found.iter().flatten().map(|found| found.change);
        if changes().any(|change| change == Change::GainNoLife)
            && !changes().any(|c| matches!(c, Change::LoseThatMuchLife | Change::DrawInstead))
        {
            return Ok(LifeGain::Nothing);
        }
        let Some(next) =
            tokens::choose(game.state, game.table, game.sink, player, found.as_slice())?
        else {
            return L::Life::try_from_i64(life)
                .map(LifeGain::Gain)
                .ok_or_else(Full::here);
        };
        applied.push(Some(next.from))?;
        if next.change == Change::GainNoLife {
            return Ok(LifeGain::Nothing);
        }
        if next.change == Change::LoseThatMuchLife {
            return L::Life::try_from_i64(life)
                .map(LifeGain::Lose)
                .ok_or_else(Full::here);
        }
        if next.change == Change::DrawInstead {
            let Origin::Ability(slot, ability) = next.from else {
                unreachable!("a static ability replaces life gained with drawing");
            };
            let by = (game.state.object_ref(slot), ability);
            return L::Life::try_from_i64(life)
                .map(|cards| LifeGain::Draw(cards, by))
                .ok_or_else(Full::here);
        }
        life = match next.change {
            // No life gain has types.
            Change::Multiply(times) | Change::MultiplyOf(times, _) => {
                life.checked_mul(times.into())
            }
            Change::Plus(more) => (i64::from(more).checked_mul(events.to_i64()))
                .and_then(|more| life.checked_add(more)),
            Change::Minus(_)
            | Change::Halve
            | Change::One
            | Change::PlusToken(_)
            | Change::PlusEach(_)
            | Change::Replace(..)
            | Change::Instead(_)
            | Change::CreateInstead(..)
            | Change::TransformAndSetLife(_)
            | Change::DrawInstead
            | Change::LoseThatMuchLife
            | Change::GainNoLife
            | Change::GainThatMuchLife => Some(life),
        }
        .ok_or_else(Full::here)?;
    }
}

/// The life `player` will gain where `events` life gain events that have not happened yet would
/// have them gain `amount` in all: [`life_gained`] without asking them which effect applies first.
/// Where one multiplies and another adds, it is the order that gains the least, which adds last, so
/// that what reads it never counts on life the player's own choice would not gain. None for a player who can't gain life (see CR 119.7).
/// `own` says that a spell or ability of theirs would have them gain it.
#[cold]
#[inline(never)]
pub(crate) fn life_to_gain<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    own: bool,
    amount: i64,
    events: i64,
) -> Result<i64, Full> {
    if amount <= 0 || !rule_change::life_can_rise(s, t, player) {
        return Ok(0);
    }
    if !(t.replaces_any()).replaces(ReplacementKind::LifeGain) {
        return Ok(amount);
    }
    let (mut more, mut times) = (0_i64, 1_i64);
    for found in gain_changes(s, t, player, own, (&[], &[]))?
        .iter()
        .flatten()
    {
        match found.change {
            Change::LoseThatMuchLife | Change::DrawInstead | Change::GainNoLife => return Ok(0),
            Change::Multiply(n) | Change::MultiplyOf(n, _) => {
                times = times.checked_mul(n.into()).ok_or_else(Full::here)?;
            }
            Change::Plus(n) => more += i64::from(n),
            Change::Minus(_)
            | Change::Halve
            | Change::One
            | Change::PlusToken(_)
            | Change::PlusEach(_)
            | Change::Replace(..)
            | Change::Instead(_)
            | Change::CreateInstead(..)
            | Change::GainThatMuchLife
            | Change::TransformAndSetLife(_) => {}
        }
    }
    (amount.checked_mul(times))
        .and_then(|life| life.checked_add(more.checked_mul(events)?))
        .ok_or_else(Full::here)
}

/// Whether the order of the effects on the battlefield that change life gains never matters and
/// none turns a gain into life loss or drawing: all of them multiply, or all of them add. Then no player is
/// asked for an order, and several gains may be applied together ([`life_gained`] with more than
/// one event).
pub(crate) fn gains_in_any_order<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    if !t.replaces_any().replaces(ReplacementKind::LifeGainPlus) {
        return true;
    }
    let pick = |_, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::GainLife(_) | Replaced::GainLifeByOwnSpellOrAbility,
            rewrite,
        } => Some(if matches!(rewrite, Rewrite::Multiply(_)) {
            0u8
        } else if matches!(rewrite, Rewrite::Plus(_)) {
            1u8
        } else {
            2u8
        }),
        _ => None,
    };
    let mut kinds =
        super::replacements(s, t, ReplacementKind::LifeGain, pick).map(|(.., kind)| kind);
    kinds
        .next()
        .is_none_or(|first| first != 2 && kinds.all(|other| other == first))
}

/// The effects on the battlefield that change a life gain of `player` and are neither among
/// `applied` nor among `before`, those that applied to the event this gain replaced (see CR 614.5), in the
/// order of the battlefield. `own` says that a spell or ability `player` controls has them gain it
/// ([`Replaced::GainLifeByOwnSpellOrAbility`]).
fn gain_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    own: bool,
    (applied, before): (&[Option<OriginIn<L>>], &[AppliedBefore<L>]),
) -> Result<Candidates<L>, Full> {
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::GainLife(players),
            rewrite,
        } if is_for(&players, player, s.controller(slot)) => Change::of(rewrite),
        Replacement {
            replaces: Replaced::GainLifeByOwnSpellOrAbility,
            rewrite,
        } if own => Change::of(rewrite),
        _ => None,
    };
    let mut found = Candidates::<L>::default();
    for (slot, ability, a, change) in super::replacements(s, t, ReplacementKind::LifeGain, pick) {
        let from = Origin::Ability(slot, ability);
        if !applied.contains(&Some(from)) && !before.contains(&(s.object_ref(slot), ability)) {
            crate::coverage::hit(a);
            found.push(Some(Candidate { from, change }))?;
        }
    }
    Ok(found)
}

/// The life `player` loses where something would have them lose `amount`
/// ([`Replacement::multiplies_life_lost`]): an effect, damage dealt to them, or a payment. Each
/// effect applies once to each loss (see [CR 614.5]): "A replacement effect doesn't invoke itself
/// repeatedly; it gets only one opportunity to affect an event". Losing no life is no event
/// for one to replace (see CR 614.7). The caller has asked whether the player can lose
/// life at all (see CR 119.8). One AND in a game
/// with no such card.
///
/// With `floored`, an ability keeps this damage from reducing the life total below a number that is
/// at least 1 ([`Rewrite::DamageLifeFloor`]), so the total is not "reduced to 0 or less".
///
/// `cause` says whether the loss is from radiation (see CR 729.1a).
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[inline]
pub(crate) fn life_lost<L: Layout, N: Number>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: N,
    floored: bool,
    cause: LifeLossCause,
) -> Result<N, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::LifeLoss) || amount.is_zero() {
        return Ok(amount);
    }
    let lost = replaced_loss(game, player, amount.to_i64(), floored, cause)?;
    N::try_from_i64(lost).ok_or_else(Full::here)
}

/// `player` gains `amount` life instead of losing it. The effects of `applied`, which applied to the
/// loss, do not apply again if something has them lose that life after all ([CR 614.5]): "it gets
/// only one opportunity to affect an event or any modified events that may replace that event."
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[cold]
#[inline(never)]
fn gain_instead<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: i64,
    applied: &[Option<OriginIn<L>>],
) -> Result<(), Full> {
    let gained = L::Life::try_from_i64(amount).ok_or_else(Full::here)?;
    let outer = game.sink.applied.len();
    for from in applied.iter().flatten() {
        if let Origin::Ability(slot, index) = *from {
            let by = game.state.object_ref(slot);
            game.sink.applied.push((by, index))?;
        }
    }
    let done = crate::game::life::gain(game, player, gained);
    while game.sink.applied.len() > outer {
        game.sink.applied.pop();
    }
    done
}

/// The affected player chooses among applicable effects ([CR 616.1](https://yawgatog.com/resources/magic-rules/#R6161)): "the affected
/// player chooses one to apply". Recheck after each multiplier, since it may make
/// the loss lethal. A replacement that sets life to a specific number changes the
/// loss to the difference, or gives life instead (see [CR 119.5](https://yawgatog.com/resources/magic-rules/#R1195)): "the player gains
/// or loses the necessary amount of life to end up with the new total."
#[cold]
#[inline(never)]
fn replaced_loss<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    mut loss: i64,
    floored: bool,
    cause: LifeLossCause,
) -> Result<i64, Full> {
    use crate::game::{ending, life};
    use crate::replacement::event::LossCause;

    layers::refresh(game.state, game.table, game.sink)?;
    let mut applied = tokens::Applied::<L>::default();
    let mut failed = None;
    while loss > 0 {
        let s = game.state();
        let now = s.player(player).life().to_i64();
        let pick = |slot, _: &Ability, r: &Replacement| match (r.replaces, r.rewrite) {
            (Replaced::LoseLife(players), Rewrite::Multiply(n))
                if if matches!(players, Players::Enchanted) {
                    s.object(slot).enchanted_player() == Some(player)
                } else {
                    is_for(&players, player, s.controller(slot))
                } =>
            {
                Some(Change::Multiply(n))
            }
            (Replaced::LifeReducedToZeroOrLess, Rewrite::TransformAndSetLifeOrLose(n))
                if !floored && loss >= now && s.controller(slot) == player =>
            {
                Some(Change::TransformAndSetLife(n))
            }
            // "A card that refers to life loss “from radiation” refers to life lost as a result of
            // the triggered ability associated with rad counters" (see CR 729.1a).
            (Replaced::RadiationLoss, Rewrite::GainThatMuchLife)
                if cause == LifeLossCause::Radiation && s.controller(slot) == player =>
            {
                Some(Change::GainThatMuchLife)
            }
            _ => None,
        };
        let mut found = Candidates::<L>::default();
        for (slot, index, ability, change) in
            super::replacements(s, game.table, ReplacementKind::LifeLoss, pick)
        {
            let from = Origin::Ability(slot, index);
            let before = (s.object_ref(slot), index);
            if !applied.as_slice().contains(&Some(from))
                && !game.sink.applied.as_slice().contains(&before)
            {
                crate::coverage::hit(ability);
                found.push(Some(Candidate { from, change }))?;
            }
        }
        let Some(next) =
            tokens::choose(game.state, game.table, game.sink, player, found.as_slice())?
        else {
            break;
        };
        applied.push(Some(next.from))?;
        match (next.from, next.change) {
            (_, Change::Multiply(n)) => loss = loss.checked_mul(n.into()).ok_or_else(Full::here)?,
            // No life is lost, so no other effect finds a loss to replace (see CR 614.6). The
            // spell or ability that is resolving has the player gain the life.
            (_, Change::GainThatMuchLife) => {
                gain_instead(game, player, loss, applied.as_slice())?;
                loss = 0;
            }
            (Origin::Ability(slot, index), Change::TransformAndSetLife(n)) => {
                let permanent = game
                    .state
                    .permanent_at(slot)
                    .expect("a replacement on the battlefield");
                let (card, face, ability) =
                    super::draws::ability_card(game.state, game.table, slot, index);
                if !crate::actions::transform::during_replacement(game, permanent)? {
                    failed = Some(LossCause::Effect {
                        source: Some(permanent.into()),
                        card,
                        face,
                        ability: Some(vellum_card::FaceAbility::Own(ability)),
                    });
                }
                loss = now.checked_sub(n.into()).ok_or_else(Full::here)?;
                if loss < 0 {
                    // Only the permanent of the player whose life it is applies (see above).
                    life::gain_by(
                        game,
                        player,
                        player,
                        L::Life::try_from_i64(-loss).ok_or_else(Full::here)?,
                    )?;
                    loss = 0;
                }
            }
            _ => unreachable!("only life-loss replacements were offered"),
        }
    }
    // See CR 104.3e: "An effect may state that a player loses the game." Finish
    // setting life before the loss of the game, even if another effect forbids it.
    if let Some(cause) = failed {
        life::lose_replaced(
            game,
            player,
            L::Life::try_from_i64(loss).ok_or_else(Full::here)?,
        )?;
        ending::lose_for(game, crate::PlayerSet::only(player), cause)?;
        return Ok(0);
    }
    Ok(loss)
}

/// `n` as each replacement effect of `kind` that `pick` accepts changes it for `player`, by
/// the number the effect has.
#[cold]
#[inline(never)]
fn changed<L: Layout, N>(
    game: &mut Game<'_, L>,
    player: Seat,
    kind: ReplacementKind,
    pick: impl Fn(&Replacement) -> Option<(Players, u8)> + Copy,
    mut n: N,
    change: impl Fn(N, u8) -> Option<N>,
) -> Result<N, Full>
where
    N: Copy,
{
    layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    let pick = |slot, _: &Ability, r: &Replacement| {
        pick(r)
            .filter(|(players, _)| is_for(players, player, s.controller(slot)))
            .map(|(_, by)| by)
    };
    for (_, _, ability, by) in super::replacements(s, game.table, kind, pick) {
        n = change(n, by).ok_or(Full::here())?;
        crate::coverage::hit(ability);
    }
    Ok(n)
}

/// How many times `player` proliferates where an instruction has them proliferate once
/// ([`Replacement::multiplies_proliferating`]). Each effect applies once (see [CR 614.5]): "A
/// replacement effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an
/// event or any modified events that may replace that event." All of them multiply, so their order
/// changes nothing. One AND in a game with no such card.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[inline]
pub(crate) fn times_proliferating<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
) -> Result<L::Count, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Proliferate) {
        return Ok(L::Count::ONE);
    }
    let pick = |r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Proliferate(players),
            rewrite: Rewrite::Multiply(times),
        } => Some((players, times)),
        _ => None,
    };
    changed(
        game,
        player,
        ReplacementKind::Proliferate,
        pick,
        L::Count::ONE,
        |n, times| L::Count::try_from_i64(n.to_i64().checked_mul(times.into())?),
    )
}

/// How many cards `player` surveils where an instruction has them surveil `n`, which is not zero
/// ([`Replacement::surveils_more`]). Each effect applies once (see [CR 614.5]): "A replacement
/// effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or
/// any modified events that may replace that event." All of them add, so their order changes
/// nothing. One AND in a game with no such card.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[inline]
pub(crate) fn surveil_count<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    n: u32,
) -> Result<u32, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Surveil) {
        return Ok(n);
    }
    let pick = |r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Surveil(players),
            rewrite: Rewrite::Plus(more),
        } => Some((players, more)),
        _ => None,
    };
    changed(
        game,
        player,
        ReplacementKind::Surveil,
        pick,
        n,
        |n, more| n.checked_add(more.into()),
    )
}

/// Who scries, and how many cards, before `explorer` explores under the control of `player`
/// ([`Replacement::scries_before_exploring`]): the controller of each permanent with such an
/// effect, once for each (see [CR 614.5]): "A replacement effect doesn’t invoke itself repeatedly;
/// it gets only one opportunity to affect an event". Every one of them has the permanent explore
/// after its scry, so which applies first changes nothing and nobody is asked. One AND, and no
/// allocation, in a game with no such card.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[inline]
pub(crate) fn scries_before_exploring<L: Layout>(
    game: &mut Game<'_, L>,
    explorer: ObjectRef<L>,
    player: Seat,
) -> Result<Vec<(Seat, u32)>, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Explore) {
        return Ok(Vec::new());
    }
    before_acting(
        game,
        ReplacementKind::Explore,
        (explorer, player),
        |r| match *r {
            Replacement {
                replaces: Replaced::Explore(filter),
                rewrite: Rewrite::ScryFirst(n),
            } => Some((*filter, n)),
            _ => None,
        },
    )
    .map(|found| found.into_iter().map(|(seat, n, _)| (seat, n)).collect())
}

/// Who draws, and how many cards, before `conniver` connives under the control of `player`
/// ([`Replacement::draws_before_conniving`]), as [`scries_before_exploring`] says of exploring:
/// the controller of each permanent with such an effect, once for each, and for each token of a
/// stack. One AND, and no allocation, in a game with no such card.
#[inline]
pub(crate) fn draws_before_conniving<L: Layout>(
    game: &mut Game<'_, L>,
    conniver: ObjectRef<L>,
    player: Seat,
) -> Result<Vec<(Seat, L::Count)>, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Connive) {
        return Ok(Vec::new());
    }
    let found = before_acting(
        game,
        ReplacementKind::Connive,
        (conniver, player),
        |r| match *r {
            Replacement {
                replaces: Replaced::Connive(filter),
                rewrite: Rewrite::DrawFirst(n),
            } => Some((*filter, n)),
            _ => None,
        },
    )?;
    (found.into_iter())
        .map(|(seat, n, tokens)| {
            let cards = u64::from(n).checked_mul(tokens);
            let cards = cards.and_then(L::Count::try_from_u64);
            Ok((seat, cards.ok_or_else(Full::here)?))
        })
        .collect()
}

/// The controller of each permanent whose effect of `kind` has them do something before `actor`
/// acts under the control of `player`, the number `read` finds in it, for a filter that accepts
/// `actor`, and how many tokens of a stack that permanent is, or 1.
#[cold]
#[inline(never)]
fn before_acting<L: Layout>(
    game: &mut Game<'_, L>,
    kind: ReplacementKind,
    (actor, player): (ObjectRef<L>, Seat),
    read: fn(&Replacement) -> Option<(Filter, u8)>,
) -> Result<Vec<(Seat, u32, u64)>, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (game.state(), game.table);
    let pick = |slot, _: &Ability, r: &Replacement| {
        let (filter, n) = read(r)?;
        let you = s.controller(slot);
        let words = s.words_of(slot);
        explorer_matches(s, t, filter, (actor, player), you, &words)
            .then(|| (you, u32::from(n), s.multiplicity(slot)))
    };
    let mut found = Vec::new();
    for (_, _, ability, first) in super::replacements(s, t, kind, pick) {
        crate::coverage::hit(ability);
        found.push(first);
    }
    Ok(found)
}

/// What replacement effects say of the coins a player flips for one instruction.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Flips {
    /// Each coin comes up as it lands.
    Fair,
    /// The coins come up heads and win ([`Replacement::wins_flips`]).
    Won,
    /// This many coins are flipped in place of each, and all but one of them ignored
    /// ([`Replacement::flips_two_ignoring_one`]).
    OneOf(u32),
}

/// The most effects that double the coins whose coins are all flipped. A player who keeps one of
/// 1,024 coins has both results to choose from as surely as one with more.
const MOST_DOUBLINGS: u32 = 10;

/// What happens to the coins `player` is about to flip for one instruction ([`Flips`]), noting
/// that they flip. Whether this is "the first time you flip one or more coins each turn" counts
/// the instructions that had them flip this turn, whoever controlled each and whether or not such
/// a permanent was there. Where the flips are won, no coin's result matters, so none is flipped
/// twice (see CR 705.3). Two tests in a game with no such card.
#[inline]
pub(crate) fn flips<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<Flips, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::CoinFlips) {
        return Ok(Flips::Fair);
    }
    replaced_flips(game, player)
}

/// [`flips`] in a game with a card that says something of them.
#[cold]
#[inline(never)]
fn replaced_flips<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<Flips, Full> {
    let flipped = (game.state).counted(game.table, Count::CoinsFlipped, Span::ThisTurn, player);
    let first = flipped.is_zero();
    game.state.count(game.table, Count::CoinsFlipped, player)?;
    layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces:
                Replaced::CoinFlips {
                    players,
                    first_each_turn,
                },
            rewrite: rewrite @ (Rewrite::WinFlips | Rewrite::FlipTwoIgnoreOne),
        } if (first || !first_each_turn) && is_for(&players, player, s.controller(slot)) => {
            Some(matches!(rewrite, Rewrite::WinFlips))
        }
        _ => None,
    };
    let (mut won, mut doublings) = (false, 0);
    for (_, _, ability, wins) in
        super::replacements(s, game.table, ReplacementKind::CoinFlips, pick)
    {
        if wins {
            won = true;
        } else {
            doublings += 1;
        }
        crate::coverage::hit(ability);
    }
    Ok(match (won, doublings) {
        (true, _) => Flips::Won,
        (false, 0) => Flips::Fair,
        (false, n) => Flips::OneOf(1 << n.min(MOST_DOUBLINGS)),
    })
}

/// How many extra dice `player` rolls and ignores the lowest of when rolling a die
/// ([`Replacement::roll_die_advantage`], see CR 706.6). Each applicable replacement effect adds 1
/// (Barbarian Class, Pixie Guide). One AND in a game with no such card.
#[inline]
pub(crate) fn extra_dice_ignore_lowest<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
) -> Result<u8, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::RollDie) {
        return Ok(0);
    }
    extra_dice(game, player)
}

/// [`extra_dice_ignore_lowest`] in a game with a card that says so.
#[cold]
#[inline(never)]
fn extra_dice<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<u8, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::RollDie(players),
            rewrite: Rewrite::ExtraDieIgnoreLowest,
        } if is_for(&players, player, s.controller(slot)) => Some(()),
        _ => None,
    };
    let mut extra = 0_u8;
    for (_, _, ability, ()) in super::replacements(s, game.table, ReplacementKind::RollDie, pick) {
        extra = extra.saturating_add(1);
        crate::coverage::hit(ability);
    }
    Ok(extra)
}
