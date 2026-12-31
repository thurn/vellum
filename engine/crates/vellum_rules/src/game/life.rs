//! Life ([CR 119](https://yawgatog.com/resources/magic-rules/#R119)): gaining and losing it.
//!
//! Implements: CR 119, CR 701.12c, CR 701.12g

use vellum_kernel::Number as _;

use vellum_card::{Act, Amount, Effect, ObjectAbility, Players, Span, Types};

use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::game::Game;
use crate::game::radiation::{self, LifeLossCause};
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{self, EventKind, Listens, MatchedEvent, Reason};
use crate::state::{
    Continuous, Count, Duration, LayerChange, ObjectRef, RuleKind, State, TurnFlag, Zone,
};
use crate::table::{Capability, GameTable};
use crate::zones;

mod teams;

/// A player gains life ([CR 119.3](https://yawgatog.com/resources/magic-rules/#R1193)): "If an
/// effect causes a player to gain life or lose life, that player's life total is adjusted
/// accordingly." Nothing happens to a player whose life total can't change or who can't gain
/// life ([`rule_change::life_can_rise`]): there is no life gain event for a replacement effect
/// or a trigger to see ([CR 119.7]): "a replacement effect that would replace a life gain event
/// affecting that player won't do anything." The spell or ability that would have them gain
/// life still resolves, and its other instructions happen.
///
/// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
///
/// A game with a card that reads the life gained this turn counts it, out of line.
#[inline]
pub fn gain<L: Layout>(game: &mut Game<'_, L>, player: Seat, amount: L::Life) -> Result<(), Full> {
    if game.table.can(Capability::LifeGainRules)
        || (game.table)
            .tally_place(Count::LifeGained, Span::ThisTurn)
            .is_some()
    {
        return gain_with_rules(game, player, amount);
    }
    let e = game.state.gain_life(player, amount)?;
    game.settle(e)
}

/// [`gain`] because of an ability that `controller` controls and that is not resolving, such as the
/// static ability whose replacement effect has the player gain the life
/// ([`Sink::resolving_for`](event::Sink::resolving_for)).
pub(crate) fn gain_by<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    let outer = game.sink.resolving_for.replace(controller);
    let done = gain(game, player, amount);
    game.sink.resolving_for = outer;
    done
}

/// Checks whether another rule prevents the gain, then records any gain before triggers read it.
/// CR 119.9: "If a player gains 0 life, no life gain event has occurred". The triggers see
/// whether it is the player's first gain this turn, which the record says before this one.
#[cold]
#[inline(never)]
fn gain_with_rules<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    gain_events(game, player, amount, L::Count::ONE)
}

/// Gains `amount` life in all for `player` as `events` life gain events, in a game with life gain
/// rules ([`gain_with_rules`]), a token stack's lifelink or a batch of like abilities
/// ([`gain_apart`]).
#[cold]
#[inline(never)]
fn gain_events<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
    events: L::Count,
) -> Result<(), Full> {
    let rules = game.table.can(Capability::LifeGainRules);
    if rules {
        if !game.table.rules_of(RuleKind::Player).is_empty() {
            crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        }
        if !rule_change::life_can_rise(game.state, game.table, player) {
            return Ok(());
        }
    }
    // "If you would gain life, you gain twice that much life instead", that much plus 1, or
    // "that player loses that much life instead", or "draw that many cards instead", after the test of whether the player can gain
    // life at all (CR 119.7).
    let amount = match crate::replacement::life_gained(game, player, amount, events)? {
        crate::replacement::LifeGain::Gain(amount) => amount,
        crate::replacement::LifeGain::Nothing => return Ok(()),
        crate::replacement::LifeGain::Lose(amount) => {
            if events <= L::Count::ONE {
                return lose(game, player, amount);
            }
            let count = events.to_i64();
            let each = L::Life::try_from_i64(amount.to_i64() / count).ok_or_else(Full::here)?;
            for _ in 0..count {
                lose(game, player, each)?;
            }
            return Ok(());
        }
        crate::replacement::LifeGain::Draw(cards, by) => {
            return draw_instead(game, player, cards, events, by);
        }
    };
    let e = game.state.gain_life(player, amount)?;
    let first = rules && !game.state.turn_flagged(TurnFlag::LifeGained, player);
    if rules && amount > L::Life::ZERO {
        game.state
            .flag_turn(game.table, TurnFlag::LifeGained, player);
    }
    // See CR 119.9: gaining 0 life adds nothing to the life gained this turn.
    if amount > L::Life::ZERO
        && (game.table)
            .tally_place(Count::LifeGained, Span::ThisTurn)
            .is_some()
    {
        let by = L::Count::try_from_i64(amount.to_i64()).ok_or(Full::here())?;
        game.state
            .count_by(game.table, Count::LifeGained, player, by)?;
    }
    let matched = MatchedEvent::LifeGained {
        player,
        amount,
        events,
        first,
        // Whatever it had deal the damage or gain the life (see CR 119.9).
        spell: game.sink.resolving_spell,
    };
    crate::replacement::event::settle_as(game.state, game.table, game.sink, e, &matched)
}

/// `player` draws `cards` cards in all instead of as many `events` separate life gain events of
/// equal size, by the ability `by` of a permanent, each event by an instruction of its own (see
/// CR 121.2). The ability is recorded as applied while they are drawn, so it does not replace again
/// a gain that comes instead of one of the draws (see [CR 614.5]): "it gets only one opportunity to
/// affect an event or any modified events that may replace that event."
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[cold]
#[inline(never)]
fn draw_instead<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: L::Life,
    events: L::Count,
    by: (ObjectRef<L>, ObjectAbility),
) -> Result<(), Full> {
    let count = events.to_i64().max(1);
    let each = L::Count::try_from_i64(cards.to_i64() / count).ok_or_else(Full::here)?;
    game.sink.applied.push(by)?;
    let mut done = Ok(());
    for _ in 0..count {
        done = done.and_then(|()| zones::drawing::draw(game, player, each));
    }
    game.sink.applied.pop();
    done
}

/// `player` gains `amount` life in all as `events` separate life gain events of equal size at
/// once: the lifelink of a token stack's combat damage, one event for each token
/// (see [CR 702.15e]): "If multiple sources with lifelink deal damage at the same time, they cause
/// separate life gain events". The life total changes once, and each "whenever you gain life"
/// ability triggers once for each event, in one batch. An effect that adds to a life gain adds to
/// each event. Several like abilities that resolve as one batch gain life this way too, each a
/// separate event. Out of line: only a game in `Large` gains life this way.
///
/// [CR 702.15e]: https://yawgatog.com/resources/magic-rules/#R70215e
#[cold]
#[inline(never)]
pub(crate) fn gain_apart<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
    events: L::Count,
) -> Result<(), Full> {
    gain_events(game, player, amount, events)
}

/// A player loses life (CR 119.3), or nothing happens if their life total can't change
/// ([CR 119.8]): "If an effect says that a player can't lose life, that player can't make an
/// exchange such that the player's life total would become lower".
///
/// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
#[inline]
pub fn lose<L: Layout>(game: &mut Game<'_, L>, player: Seat, amount: L::Life) -> Result<(), Full> {
    lose_from(game, player, amount, LifeLossCause::Ordinary)
}

/// [`lose`], with what has the player lose the life, which an effect that replaces the loss may
/// ask.
#[inline]
fn lose_from<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
    cause: LifeLossCause,
) -> Result<(), Full> {
    if !game.table.rules_of(RuleKind::Player).is_empty() {
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        if !rule_change::life_can_fall(game.state, game.table, player) {
            return Ok(());
        }
    }
    // "If an opponent would lose life, they lose twice that much life instead", after the test of
    // whether the player can lose life at all.
    let amount = crate::replacement::life_lost(game, player, amount, false, cause)?;
    lose_replaced(game, player, amount)
}

/// Commit the final loss once the replacements have applied. A loss replaced by a
/// gain or an unchanged total produces no loss event (see [CR 614.6](https://yawgatog.com/resources/magic-rules/#R6146)): "If an event
/// is replaced, it never happens."
pub(crate) fn lose_replaced<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    if amount.is_zero() {
        return Ok(());
    }
    let e = game.state.lose_life(player, amount)?;
    note_life_lost(game.state, game.table, player, amount)?;
    game.settle(e)?;
    if let Some(by) = game.sink.resolving_for
        && (game.table.listens_anywhere()).hears(EventKind::LifeLostExactly)
    {
        crate::stack::trigger::life_lost_to_effect(game.state, game.table, player, amount, by)?;
    }
    Ok(())
}

/// `player` pays `amount` life, which they were found able to pay ([`can_pay`]): they lose it
/// ([CR 119.4]): "If a player pays life, the payment is subtracted from their life total; in other
/// words, the player loses that much life." Every payment of life comes here, and life that an
/// effect takes goes to [`lose`]. In a game with a card that has a player exile cards of their
/// library instead ([`vellum_card::Governed::PayLifeFromLibrary`]), it asks for that; every other
/// game pays one test of its rules.
///
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
#[inline]
pub(crate) fn pay<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    if !game.table.rules_of(RuleKind::PayLife).is_empty() {
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        if pays_from_library(game.state, game.table, player, amount) {
            return exile_as_payment(game, player, amount);
        }
    }
    lose_alone(game, player, amount)?;
    paid(game, player, amount)
}

/// Has the abilities that trigger whenever a player pays life see that `player` just paid
/// `amount` ([`Act::PaysLife`]). Paying 0 life is none. Every game without such a card pays one
/// test of its capabilities.
#[inline]
pub(crate) fn paid<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    if game.table.can(Capability::WatchesLifePaid) && !amount.is_zero() {
        return raise_paid(game, player, amount);
    }
    Ok(())
}

/// [`paid`] in a game with an ability that triggers on it.
#[cold]
#[inline(never)]
fn raise_paid<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    let amount = L::Count::try_from_i64(amount.to_i64()).ok_or(Full::here())?;
    crate::stack::trigger::player_acted_amount(
        game.state,
        game.table,
        player,
        Act::PaysLife,
        amount,
    )
}

/// [`lose`] for a payment, which is an event of its own whatever else happens as the cost is paid
/// or the instruction is carried out, unless each player pays at the same time (see CR 101.4).
#[inline]
pub(crate) fn lose_alone<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    let alone = game
        .table
        .listens_anywhere()
        .hears(EventKind::LifeLostExactly)
        && !game.state.holds_event();
    if !alone {
        return lose(game, player, amount);
    }
    let outer = event::interrupt(game.state, game.table);
    lose(game, player, amount)?;
    event::resume(game.state, outer);
    Ok(())
}

/// Whether `player` exiles `amount` cards from the top of their library rather than paying that
/// much life: a rule change in force says so of them, and their library has as many cards. Paying
/// no life is nothing to replace.
#[cold]
#[inline(never)]
pub(crate) fn pays_from_library<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    amount: L::Life,
) -> bool {
    let rules = s.rules_for(player).common(t.rules_of(RuleKind::PayLife));
    !rules.is_empty()
        && amount > L::Life::ZERO
        && usize::try_from(amount.to_i64()).is_ok_and(|n| s.library(player).len() >= n)
}

/// Exiles the top `amount` cards of `player`'s library instead of paying that much life
/// (see [CR 614.1a]): "Effects that use the word "instead" are replacement effects." However many
/// permanents say it, the cards are exiled once, as the first of them leaves no payment for the
/// others to replace (see [CR 614.6]): "If an event is replaced, it never happens."
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
#[cold]
#[inline(never)]
fn exile_as_payment<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    let n = usize::try_from(amount.to_i64()).map_err(|_| Full::here())?;
    let cards = game.state.library_cards_from_top(player).take(n).collect();
    zones::move_all_by(game, player, cards, Zone::Exile, Reason::Effect)
}

/// Adds `amount` to the life `player` lost this turn, in a game with a card that reads it
/// (`vellum_kernel`'s `Capability::LifeLost`), and in a game with speed lets it raise the
/// active player's ([`super::speed::lost_life`]): life lost to an effect, to damage
/// (see [CR 120.3a]): "Damage dealt to a player by a source without infect causes that player
/// to lose that much life." and by paying it ([CR 119.4]) all count. Every game without such a
/// card pays one test of its capabilities.
///
/// [CR 120.3a]: https://yawgatog.com/resources/magic-rules/#R1203a
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
#[inline]
pub(crate) fn note_life_lost<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    amount: impl vellum_kernel::Number,
) -> Result<(), Full> {
    if t.can_either(Capability::LifeLost, Capability::Speed) {
        note_life_lost_cold(s, t, player, amount.to_i64())?;
    }
    Ok(())
}

/// [`note_life_lost`] for damage dealt to `player`, in a game whose table has
/// `Capability::LifeLost` or `Capability::Speed`: adds the life lost, and returns whether a "whenever a player loses
/// life" trigger must now be matched for it, once the damage event has settled ([`lost`]).
/// Combat damage is not: all the combat damage of a step is one life loss for each player, which
/// the combat damage step matches after it is dealt (see CR 510.2).
#[cold]
#[inline(never)]
pub(crate) fn lost_to_damage<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    amount: L::Count,
    combat: bool,
) -> Result<bool, Full> {
    note_life_lost_cold(s, t, player, amount.to_i64())?;
    Ok(!combat && !amount.is_zero() && t.listens_anywhere().intersects(Listens::LIFE_LOST))
}

/// Matches the "whenever a player loses life" triggers for `player` losing `amount` life to
/// damage, which no [`crate::replacement::event::Event::LifeLoss`] says. Life lost to an effect
/// or to a payment is matched from its own event.
#[cold]
#[inline(never)]
pub(crate) fn lost<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    amount: impl vellum_kernel::Number,
) -> Result<(), Full> {
    let amount = L::Life::try_from_i64(amount.to_i64()).ok_or(Full::here())?;
    crate::stack::trigger::life_lost(s, t, player, amount)
}

#[cold]
#[inline(never)]
fn note_life_lost_cold<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    amount: i64,
) -> Result<(), Full> {
    if amount > 0 {
        let by = L::Count::try_from_i64(amount).ok_or(Full::here())?;
        s.count_by(t, Count::LifeLost, player, by)?;
        if t.can(Capability::Speed) {
            super::speed::lost_life(s, t, player)?;
        }
    }
    Ok(())
}

/// Whether `player` can pay `amount` life: they have that much ([`State::has_life_to_pay`],
/// [CR 119.4]), and their life total can change ([CR 119.8]): "a cost that involves having that
/// player pay life can't be paid." Every rule that asks whether life can be paid asks here.
///
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
/// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
#[inline]
pub(crate) fn can_pay<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, amount: u8) -> bool {
    s.has_life_to_pay(player, amount) && (amount == 0 || rule_change::life_can_fall(s, t, player))
}

/// [`can_pay`] for an amount of life a resolving effect has worked out, which may be more than
/// a printed cost holds: cumulative upkeep's for each age counter.
pub(crate) fn can_pay_total<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    amount: L::Life,
) -> bool {
    amount.is_zero()
        || (s.player(player).life() >= amount && rule_change::life_can_fall(s, t, player))
}

/// Whether life can be paid for `player` to cast spells and to activate abilities that aren't mana
/// abilities: no rule change in force says "Players can't pay life to cast spells or to activate
/// abilities that aren't mana abilities." ([`vellum_card::Governed::PayLifeToCastOrActivate`], see
/// CR 118.3). One test while no card of the game says it.
#[inline]
pub(crate) fn pays_to_cast<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let of_kind = t.rules_of(RuleKind::CantPayLifeToCast);
    (of_kind.is_empty() || s.rules_for(player).common(of_kind).is_empty())
        && !rule_change::payment_restricted(s, t, player)
}

/// Whether any positive life payment is allowed for a mana ability. A prohibition limited to
/// nonmana abilities leaves this alone (see CR 605.3a). Paying zero is always legal (see CR 119.4b).
#[inline]
pub(crate) fn pays_for_mana<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    rule_change::life_can_fall(s, t, player) && !rule_change::payment_restricted(s, t, player)
}

/// [`can_pay`] for the cost of a spell or of an activated ability that isn't a mana ability. 0 life
/// can always be paid (see CR 119.4b).
#[inline]
pub(crate) fn can_pay_to_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    amount: u8,
) -> bool {
    can_pay(s, t, player, amount) && (amount == 0 || pays_to_cast(s, t, player))
}

/// [`can_pay_total`] for the cost of a spell or of an activated ability that isn't a mana ability.
pub(crate) fn can_pay_total_to_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    amount: L::Life,
) -> bool {
    can_pay_total(s, t, player, amount) && (amount.is_zero() || pays_to_cast(s, t, player))
}

/// Note the life total when this instruction resolves (see [CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)):
/// "The controller of the spell or ability follows its instructions in the order written."
pub(crate) fn note_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Full> {
    if let Some(source) = run.scene().subject.of.source
        && let Some(player) = run.one(players)
    {
        let game = run.game();
        let life = game.state.player(player).life();
        game.state.note_life(game.table, source, life)?;
    }
    Ok(run.outcome())
}

/// [`Effect::GainLife`](vellum_card::Effect::GainLife): "[Player] gains [amount] life." The
/// outcome is the life gained.
pub(crate) fn gain_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    amount: Amount,
) -> Result<Outcome<L>, Full> {
    let amount: L::Life = run
        .scene()
        .amount(amount)?
        .to_layout()
        .ok_or(Full::here())?;
    change(
        run,
        players,
        |game, player| gain(game, player, amount),
        amount.is_zero(),
    )
}

/// [`Effect::LoseLife`](vellum_card::Effect::LoseLife): "[Player] loses [amount] life." The
/// outcome is the life lost.
pub(crate) fn lose_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    amount: Amount,
) -> Result<Outcome<L>, Full> {
    let amount = L::Life::try_from_i64(run.scene().value(amount)?.max(0)).ok_or(Full::here())?;
    let table = run.game().table;
    let cause = radiation::cause_of(run, table);
    if run.state().shares_totals() {
        return teams::lose(run, players, amount, cause);
    }
    change(
        run,
        players,
        |game, player| lose_from(game, player, amount, cause),
        amount.is_zero(),
    )
}

/// [`Effect::SetLife`](vellum_card::Effect::SetLife): "[Player]'s life total becomes [amount]"
/// ([CR 119.5]): "If an effect sets a player's life total to a specific number, the player gains
/// or loses the necessary amount of life to end up with the new total." The gain or loss is an
/// ordinary one, which replacement effects and triggers see, and a player who can't gain or lose
/// that life keeps their total. A total that is already the number changes nothing. The outcome is
/// the life gained or lost.
///
/// [CR 119.5]: https://yawgatog.com/resources/magic-rules/#R1195
#[cold]
#[inline(never)]
pub(crate) fn set_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    to: Amount,
) -> Result<Outcome<L>, Full> {
    let to = run.scene().value(to)?;
    change(
        run,
        players,
        |game, player| set_total(game, player, to),
        false,
    )
}

/// See [CR 119.5]: "the player gains or loses the necessary amount of life to end up
/// with the new total." A replacement effect sets life the same way as an instruction.
///
/// [CR 119.5]: https://yawgatog.com/resources/magic-rules/#R1195
pub(crate) fn set_total<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    to: i64,
) -> Result<(), Full> {
    let now = game.state.player(player).life().to_i64();
    let by = i64::try_from(now.abs_diff(to)).map_err(|_| Full::here())?;
    let by = L::Life::try_from_i64(by).ok_or(Full::here())?;
    match now.cmp(&to) {
        std::cmp::Ordering::Less => gain(game, player, by),
        std::cmp::Ordering::Greater => lose(game, player, by),
        std::cmp::Ordering::Equal => Ok(()),
    }
}

/// [`Effect::ExchangeLife`](vellum_card::Effect::ExchangeLife): "exchange life totals with
/// [player]" and [`Effect::ExchangeLifeBetween`](vellum_card::Effect::ExchangeLifeBetween): "have
/// two players exchange life totals" ([CR 701.12c]): "When life totals are exchanged, each player
/// gains or loses the amount of life necessary to equal the other player's previous life total.
/// Replacement effects may modify these gains and losses, and triggered abilities may trigger on
/// them." When either player can't gain or lose that life, nothing happens ([CR 119.7],
/// [CR 119.8]). The gain and the loss are shown together. The outcome is the life the controller
/// lost.
///
/// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
/// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
/// [CR 701.12c]: https://yawgatog.com/resources/magic-rules/#R70112c
#[cold]
#[inline(never)]
pub(crate) fn exchange_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &Effect,
) -> Result<Outcome<L>, Full> {
    let Some((a, b)) = exchange_pair(run, effect) else {
        return Ok(Outcome::NOTHING);
    };
    let Some((first, second)) = exchangeable(run, a, b) else {
        return Ok(Outcome::NOTHING);
    };
    let (gains, loses) = if first < second { (a, b) } else { (b, a) };
    let you = run.resolution().controller();
    let game = run.game();
    let before = game.state.player(you).life().to_i64();
    let amount = i64::try_from(first.abs_diff(second)).map_err(|_| Full::here())?;
    let amount = L::Life::try_from_i64(amount).ok_or(Full::here())?;
    game.sink.together();
    let exchanged = lose(game, loses, amount).and_then(|()| gain(game, gains, amount));
    game.sink.apart();
    exchanged?;
    let now = game.state.player(you).life().to_i64();
    let lost = before.saturating_sub(now).max(0);
    Outcome::of(
        Bitboard::EMPTY,
        u32::try_from(lost).map_err(|_| Full::here())?,
    )
}

/// The characteristic of a creature that [`exchange_stat_instruction`] exchanges with a life
/// total.
#[derive(Clone, Copy)]
enum Stat {
    Power,
    Toughness,
}

/// [`Effect::ExchangeLifeAndPower`](vellum_card::Effect::ExchangeLifeAndPower) and
/// [`Effect::ExchangeLifeAndToughness`](vellum_card::Effect::ExchangeLifeAndToughness): "exchange
/// [player]'s life total with [object]'s power" or toughness ([CR 701.12g]): "In such an exchange, each value
/// becomes equal to the previous value of the other. If either of those values is a life total,
/// the affected player gains or loses the amount of life necessary to equal the other value.
/// Replacement effects may modify this gain or loss, and triggered abilities may trigger on it."
/// Both are read before either changes. The power or toughness becomes the previous life total by
/// a layer 7b effect that lasts for the rest of the game (see [CR 613.4b]): "Effects that set power
/// and/or toughness to a specific number or value are applied." Whatever a replacement effect
/// makes of the life gained or lost, counters and other changes of it apply after it. The life
/// total is set as [CR 119.5] says: "the player gains or loses the necessary amount of life to end
/// up with the new total."
///
/// Nothing happens unless all of it can: "A player who can't gain life can't be given a higher life
/// total this way, and a player who can't lose life can't be given a lower life total this way", and
/// an object that has left the battlefield or is no creature has neither to exchange (see
/// CR 208.3). A negative value is exchanged as it is, because the effect sets a life total (see
/// CR 107.1b). The life and the creature are shown changing together. The outcome is the creature.
///
/// [CR 119.5]: https://yawgatog.com/resources/magic-rules/#R1195
/// [CR 613.4b]: https://yawgatog.com/resources/magic-rules/#R6134b
/// [CR 701.12g]: https://yawgatog.com/resources/magic-rules/#R70112g
#[cold]
#[inline(never)]
pub(crate) fn exchange_stat_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &Effect,
) -> Result<Outcome<L>, Full> {
    let (player, object, stat) = if let Effect::ExchangeLifeAndPower { player, object } = *effect {
        (player, object, Stat::Power)
    } else if let Effect::ExchangeLifeAndToughness { player, object } = *effect {
        (player, object, Stat::Toughness)
    } else {
        return Ok(Outcome::NOTHING);
    };
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let Some(slot) = crate::zones::tokens::stack::sole_permanent(run, object) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let (s, t) = (&*game.state, game.table);
    let Some(creature) = s.permanent_at(slot) else {
        return Ok(Outcome::NOTHING);
    };
    let life = s.player(player).life().to_i64();
    let value = match stat {
        Stat::Power => s.power(t, slot).to_i64(),
        Stat::Toughness => s.toughness(t, slot).to_i64(),
    };
    let possible = match life.cmp(&value) {
        std::cmp::Ordering::Less => rule_change::life_can_rise(s, t, player),
        std::cmp::Ordering::Greater => rule_change::life_can_fall(s, t, player),
        std::cmp::Ordering::Equal => true,
    };
    if !possible || !s.types(t, slot).contains(Types::CREATURE) {
        return Ok(Outcome::NOTHING);
    }
    let new_value = L::Pt::try_from_i64(life).ok_or(Full::here())?;
    let change = match stat {
        Stat::Power => LayerChange::SetBasePower(new_value),
        Stat::Toughness => LayerChange::SetBaseToughness(new_value),
    };
    let by = i64::try_from(life.abs_diff(value)).map_err(|_| Full::here())?;
    let by = L::Life::try_from_i64(by).ok_or(Full::here())?;
    game.sink.together();
    let exchanged = match life.cmp(&value) {
        std::cmp::Ordering::Less => gain(game, player, by),
        std::cmp::Ordering::Greater => lose(game, player, by),
        std::cmp::Ordering::Equal => Ok(()),
    }
    .and_then(|()| {
        let base = Continuous::Layer(creature, change);
        crate::continuous::start(game, resolution, base, Duration::Indefinite)
    });
    game.sink.apart();
    exchanged?;
    Ok(Outcome::acted_on(run.state(), Bitboard::single(slot)))
}

/// The two players whose totals `effect` exchanges, None for any other instruction.
pub(crate) fn exchange_pair<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &Effect,
) -> Option<(Seat, Seat)> {
    if let Effect::ExchangeLife { with } = *effect {
        exchange_with(run, with)
    } else if let Effect::ExchangeLifeBetween(players) = *effect {
        exchange_between(run, players)
    } else {
        None
    }
}

/// The resolving ability's controller and the player `with` names, if that is another player.
fn exchange_with<L: Layout>(run: &mut Run<'_, '_, L>, with: Players) -> Option<(Seat, Seat)> {
    let you = run.resolution().controller();
    let other = run.one(with).filter(|&other| other != you)?;
    Some((you, other))
}

/// The two players `players` names, the ability's controller first where it is one of them. A
/// target that is no longer legal leaves only one, and then nothing is exchanged
/// (see [CR 701.12a]): "if the entire exchange can't be completed, no part of the exchange
/// occurs."
///
/// [CR 701.12a]: https://yawgatog.com/resources/magic-rules/#R70112a
fn exchange_between<L: Layout>(run: &mut Run<'_, '_, L>, players: Players) -> Option<(Seat, Seat)> {
    let you = run.resolution().controller();
    let mut named = run.in_turn_order(players);
    let (a, b) = (named.next()?, named.next()?);
    if named.next().is_some() || a == b {
        return None;
    }
    Some(if b == you { (b, a) } else { (a, b) })
}

/// The life totals of `a` and `b`, while an exchange of the two would change them: they differ,
/// the player with less can gain life, and the player with more can lose it
/// ([`exchange_instruction`]).
pub(crate) fn exchangeable<L: Layout>(
    run: &mut Run<'_, '_, L>,
    a: Seat,
    b: Seat,
) -> Option<(i64, i64)> {
    let game = run.game();
    let life = |player| game.state.player(player).life().to_i64();
    let (first, second) = (life(a), life(b));
    let (gains, loses) = if first < second { (a, b) } else { (b, a) };
    (first != second
        && rule_change::life_can_rise(game.state, game.table, gains)
        && rule_change::life_can_fall(game.state, game.table, loses))
    .then_some((first, second))
}

/// Each of `players` gains or loses `amount` life with `change`, in turn order (see CR 101.4).
/// None of it is no event.
pub(super) fn change<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    change: impl Fn(&mut Game<'_, L>, Seat) -> Result<(), Full>,
    zero: bool,
) -> Result<Outcome<L>, Full> {
    if zero {
        return Ok(Outcome::NOTHING);
    }
    let mut total = 0_u64;
    for player in run.in_turn_order(players) {
        let game = run.game();
        // One who left keeps the life they had (see CR 800.4i).
        if game.state.has_departures() && !game.state.players().contains(player) {
            continue;
        }
        let before = game.state.player(player).life();
        change(game, player)?;
        let diff = vellum_kernel::Number::to_i64(game.state.player(player).life())
            .abs_diff(vellum_kernel::Number::to_i64(before));
        total += diff;
    }
    Outcome::of(
        Bitboard::EMPTY,
        u32::try_from(total).map_err(|_| Full::here())?,
    )
}
