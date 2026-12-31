//! Cumulative upkeep ([CR 702.24]): a triggered ability that imposes an increasing cost on a
//! permanent.
//!
//! [CR 702.24]: https://yawgatog.com/resources/magic-rules/#R70224
//!
//! The ability is [`Ability::cumulative_upkeep`], a triggered ability of its controller's
//! upkeep that holds the cost for one age counter, or [`Ability::cumulative_upkeep_action`]
//! whose cost is an action. Its effect, [`Effect::CumulativeUpkeep`] or
//! [`KeywordEffect::CumulativeUpkeepAction`], puts the counter on, then asks one question with
//! the cost for every age counter on the permanent: mana with [`Purpose::UnlessPays`], life
//! with [`Purpose::UnlessPaysLife`], both together with the first of these, permanents to sacrifice with [`Purpose::MaySacrifice`],
//! cards to discard with [`Purpose::MayPay`], or an action with [`Purpose::May`].
//!
//! Implements: CR 702.24
//!
//! [`Ability::cumulative_upkeep`]: vellum_card::Ability::cumulative_upkeep
//! [`Ability::cumulative_upkeep_action`]: vellum_card::Ability::cumulative_upkeep_action
//! [`Effect::CumulativeUpkeep`]: vellum_card::Effect::CumulativeUpkeep
//! [`KeywordEffect::CumulativeUpkeepAction`]: vellum_card::KeywordEffect::CumulativeUpkeepAction
//! [`Purpose::UnlessPays`]: vellum_card::Purpose::UnlessPays
//! [`Purpose::UnlessPaysLife`]: vellum_card::Purpose::UnlessPaysLife
//! [`Purpose::May`]: vellum_card::Purpose::May
//! [`Purpose::MaySacrifice`]: vellum_card::Purpose::MaySacrifice
//! [`Purpose::MayPay`]: vellum_card::Purpose::MayPay

mod mana_total;

use vellum_card::{
    Ability, Amount, ChosenKind, Colors, CostPart, CounterKind, DecisionKind, Effect, Filter,
    ManaColor, Node, Objects, PaidAmount, Players, Prompt, Purpose, TriggerEvent, UpkeepAction,
    UpkeepLimit, Zone,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::{Flow, Stop};
use crate::casting::payment;
use crate::continuous::rule_change;
use crate::decision::{Decision, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices, no_primitive};
use crate::layout::{Layout, Queue as _};
use crate::mana;
use crate::state::{AbilityRef, PendingTrigger, State, TriggerInfo};
use crate::table::GameTable;
use crate::zones::tokens::stack::split_one;

/// "Put an age counter on this permanent."
static AGE: Effect = Effect::AddCounters {
    objects: Objects::This,
    kind: CounterKind::Age,
    count: Amount::Fixed(1),
};

/// "If you don't, sacrifice it."
static SACRIFICE: Effect = Effect::Sacrifice(Objects::This);

/// Every card in every graveyard.
static ALL_GRAVEYARDS: Objects = Objects::InZoneOf {
    zone: Zone::Graveyard,
    players: &Players::EachPlayer,
    filter: Filter::Any,
};

/// [`Effect::CumulativeUpkeep`] ([CR 702.24a]): "“Cumulative upkeep [cost]” means “At the
/// beginning of your upkeep, if this permanent is on the battlefield, put an age counter on
/// this permanent. Then you may pay [cost] for each age counter on it. If you don't, sacrifice
/// it.”" The counters are counted as it resolves, whichever ability put them there
/// ([CR 702.24b]): "each cumulative upkeep ability will count the total number of age counters
/// on the permanent at the time that ability resolves." The whole cost is paid at once or not
/// at all (CR 702.24a): "Partial payments aren't allowed." So it is one question with the
/// total, which a player who can't pay all of it is not asked. A permanent that has left the
/// battlefield gets no counter and is not paid for. One that no counter could be put on, and that
/// has none, owes nothing and is kept without a question.
///
/// The permanent may itself be sacrificed for its cost, and is then not sacrificed again.
///
/// [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a
/// [CR 702.24b]: https://yawgatog.com/resources/magic-rules/#R70224b
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Flow {
    if run.permanents(Objects::This).slots().is_empty() {
        return run.carry_out_or_nothing(None);
    }
    run.carry_out(&AGE)?;
    let ages = run
        .scene()
        .amount(Amount::Counters(Objects::This, CounterKind::Age))?;
    if ages.to_u64() == 0 {
        return run.carry_out_or_nothing(None);
    }
    // The question is about the permanent the payment keeps.
    let about = run.scene().objects(Objects::This);
    let (game, resolution) = run.resolving();
    let (cost, player) = (resolution.ability.cost(), resolution.controller());
    let spent = match cost.parts() {
        parts @ ([] | [CostPart::Life(_)]) if parts.is_empty() || !cost.mana.is_zero() => {
            // Life beside mana is paid with it, both once for each counter or neither.
            let life = if let [CostPart::Life(n)] = parts {
                u64::from(*n).saturating_mul(ages.to_u64())
            } else {
                0
            };
            let paying = mana::Paying::cumulative_upkeep(game.table);
            let paying = if reads_upkeep_mana_colors(game.state, game.table, about) {
                paying.reading_colors()
            } else {
                paying
            };
            let times = (ages.to_u64(), life);
            mana_total::may_pay(game, resolution, player, times, about, paying)?
        }
        [CostPart::Life(n)] => {
            let ages = L::Life::try_from_i64(ages.to_i64()).ok_or(Full::here())?;
            let total = L::Life::from(*n).checked_mul(ages).ok_or(Full::here())?;
            let paid = payment::may_pay_life(
                game,
                resolution,
                player,
                total,
                payment::UNLESS_LIFE,
                about,
            )?;
            paid.then_some([L::Mana::ZERO; mana::KINDS])
        }
        [CostPart::Chosen(action, chosen)] if cost.mana.is_zero() => {
            let times = ages.to_u64();
            let paid = payment::may_give_up_times(run, player, (*action, chosen), times, about)?;
            paid.then_some([L::Mana::ZERO; mana::KINDS])
        }
        _ => no_primitive(&cost),
    };
    finish(run, player, spent)
}

/// [`KeywordEffect::CumulativeUpkeepAction`](vellum_card::KeywordEffect::CumulativeUpkeepAction)
/// ([CR 702.24a]): puts an age counter on the permanent, checks whether `upkeep.limit` allows
/// paying for every age counter, asks once with [`Purpose::May`], and on yes carries out
/// `upkeep.each` once per age counter. Otherwise sacrifices the permanent.
///
/// [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a
#[cold]
#[inline(never)]
pub(crate) fn action<L: Layout>(run: &mut Run<'_, '_, L>, upkeep: &'static UpkeepAction) -> Flow {
    if run.permanents(Objects::This).slots().is_empty() {
        return run.carry_out_or_nothing(None);
    }
    run.carry_out(&AGE)?;
    let ages = run
        .scene()
        .amount(Amount::Counters(Objects::This, CounterKind::Age))?
        .to_u64();
    let about = run.scene().objects(Objects::This);
    let player = run.resolution().controller();
    let paid = if can_pay_action(run, upkeep, ages) {
        let (game, resolution) = run.resolving();
        // The question words how many times the action is taken.
        let times = u16::try_from(ages).unwrap_or(u16::MAX);
        let ask = Prompt::new(Purpose::May).count(times);
        let yes = choices::yes_no(game, resolution, player, ask, about)?;
        if yes {
            for _ in 0..ages {
                pay_action_once(run, upkeep, player)?;
            }
            Some([L::Mana::ZERO; mana::KINDS])
        } else {
            None
        }
    } else {
        None
    };
    finish(run, player, paid)
}

/// Completes a cumulative upkeep resolution: queues [`TriggerEvent::CumulativeUpkeepPaid`]
/// triggers if paid. If not, queues [`TriggerEvent::CumulativeUpkeepUnpaid`] triggers and sacrifices
/// the permanent, which may be one that can't be sacrificed.
fn finish<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    spent: Option<[L::Mana; mana::KINDS]>,
) -> Flow {
    if let Some(spent) = spent {
        queue_paid(run, TriggerEvent::CumulativeUpkeepPaid, player, spent)?;
        run.carry_out_or_nothing(None)
    } else {
        // Before the sacrifice, while the permanent still has the ability.
        let spent = [L::Mana::ZERO; mana::KINDS];
        queue_paid(run, TriggerEvent::CumulativeUpkeepUnpaid, player, spent)?;
        run.carry_out_or_nothing(Some(&SACRIFICE))
    }
}

/// Whether `upkeep` can be paid `ages` times in the current state (see CR 118.3, see CR 119.7).
fn can_pay_action<L: Layout>(
    run: &Run<'_, '_, L>,
    upkeep: &'static UpkeepAction,
    ages: u64,
) -> bool {
    if ages == 0 {
        return true;
    }
    let scene = run.scene();
    let (s, t) = (scene.s, scene.t);
    match upkeep.limit {
        UpkeepLimit::None => {
            if is_opponent_gains_life(upkeep.each) {
                run.in_turn_order(Players::EachOpponent)
                    .any(|opp| !rule_change::cant_gain_life(s, t, opp))
            } else {
                true
            }
        }
        UpkeepLimit::AnyOf(objects) => {
            let mut pool = run.scene().objects(objects);
            if let Some(kind) = added_counter_kind(upkeep.each) {
                pool =
                    pool.filter(|slot| !rule_change::permanent_cant_get_counters(s, t, slot, kind));
            }
            !pool.is_empty()
        }
        UpkeepLimit::OnceEach(objects) => {
            let mut pool = run.scene().objects(objects);
            if let Some(kind) = added_counter_kind(upkeep.each) {
                pool =
                    pool.filter(|slot| !rule_change::permanent_cant_get_counters(s, t, slot, kind));
            }
            s.each_token(pool).count() >= ages
        }
        UpkeepLimit::CardsOfOneGraveyard(n) => {
            let n = u64::from(n);
            if n == 0 {
                return false;
            }
            let cards = run.scene().objects(ALL_GRAVEYARDS);
            graveyard_groups(s, cards)
                .into_iter()
                .map(|gy| u64::from(s.unstacked(gy).count()) / n)
                .sum::<u64>()
                >= ages
        }
    }
}

/// Carries out `upkeep.each` once while paying a cumulative upkeep action, excluding players who
/// can't gain life (see CR 119.7) and permanents that can't get counters (see CR 118.3).
fn pay_action_once<L: Layout>(
    run: &mut Run<'_, '_, L>,
    upkeep: &'static UpkeepAction,
    player: Seat,
) -> Result<(), Stop> {
    // "An opponent gains N life": leave out opponents who can't gain life (see CR 119.7).
    if let Effect::Sequence(
        [
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Opponent,
                among: None,
            },
            gain @ Effect::GainLife {
                player: Players::Chosen,
                ..
            },
        ],
    ) = upkeep.each
    {
        let eligible: Vec<Seat> = {
            let scene = run.scene();
            let (s, t) = (scene.s, scene.t);
            run.in_turn_order(Players::EachOpponent)
                .filter(|&opp| !rule_change::cant_gain_life(s, t, opp))
                .collect()
        };
        let chosen = match eligible.as_slice() {
            [] => return Ok(()),
            &[only] => only,
            &[first, ..] => {
                let mut list: L::Queue<Opt<L>, { crate::decision::OPTIONS }> = Default::default();
                for &opp in &eligible {
                    list.push(Opt::Player(opp))?;
                }
                let (game, resolution) = run.resolving();
                let prompt = Prompt::new(Purpose::ChoosePlayer).most(1);
                let d = Decision::options(player, DecisionKind::ChooseObject, list, prompt);
                let answer = resolution.answer(game, &d)?;
                match d.candidates.option(answer) {
                    Some(Opt::Player(opp)) => opp,
                    _ => first,
                }
            }
        };
        run.remember_chosen(ChosenValue::Player(chosen));
        run.carry_out(gain)?;
        return Ok(());
    }
    // "Put a [kind] counter on [permanent]": leave out permanents that can't get counters (see CR 118.3).
    if let Effect::Sequence(
        [
            Effect::Choose {
                among,
                prompt,
                optional: false,
                hidden: false,
                ..
            },
            add @ Effect::AddCounters {
                objects: Objects::Those,
                kind,
                ..
            },
        ],
    ) = upkeep.each
    {
        let pool = {
            let scene = run.scene();
            let (s, t) = (scene.s, scene.t);
            scene
                .objects(*among)
                .filter(|slot| !rule_change::permanent_cant_get_counters(s, t, slot, *kind))
        };
        if pool.is_empty() {
            return Ok(());
        }
        // The tokens of one stack are interchangeable, so a lone slot asks nothing. The counter
        // then goes on one token of it, not on all.
        let picked = if let Some(only) = pool.one_per_stack().sole() {
            only
        } else {
            let (game, resolution) = run.resolving();
            choices::pick(game, resolution, player, pool, *prompt)?
        };
        let game = run.game();
        let picked = split_one(game.state, game.sink, picked)?;
        let outcome = Outcome::acted_on(run.state(), Bitboard::single(picked));
        run.carry_out_after(outcome, add)?;
        return Ok(());
    }
    // "Put N cards from a single graveyard ...": first pick fixes the graveyard, rest come from it alone.
    if let UpkeepLimit::CardsOfOneGraveyard(n) = upkeep.limit
        && let Effect::Sequence([Effect::ChooseCards { .. }, rest]) = upkeep.each
    {
        return pay_cards_of_one_graveyard(run, player, n, rest);
    }
    run.carry_out(upkeep.each)?;
    Ok(())
}

/// Picks `n` cards from a single graveyard (first card fixes the graveyard) and runs `rest` on them.
fn pay_cards_of_one_graveyard<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    n: u8,
    rest: &'static Effect,
) -> Result<(), Stop> {
    let n_u32 = u32::from(n);
    let all_gy = run.scene().objects(ALL_GRAVEYARDS);
    let groups: Vec<Bitboard<L::Slot>> = graveyard_groups(run.state(), all_gy)
        .into_iter()
        .filter(|&gy| run.state().unstacked(gy).count() >= n_u32)
        .collect();
    if groups.is_empty() {
        return Ok(());
    }
    let chosen = if groups.len() == 1 && run.state().unstacked(groups[0]).count() == n_u32 {
        groups[0]
    } else {
        let mut eligible = Bitboard::EMPTY;
        for &gy in &groups {
            eligible |= gy;
        }
        let prompt = Prompt::new(Purpose::Choose).most(u16::from(n));
        let first = {
            let (game, resolution) = run.resolving();
            choices::pick(game, resolution, player, eligible, prompt)?
        };
        let mut chosen = Bitboard::single(first);
        let mut rest_gy = groups
            .iter()
            .copied()
            .find(|gy| gy.contains(first))
            .expect("picked card is in an eligible graveyard")
            & !chosen;
        let remaining = n_u32 - 1;
        if run.state().unstacked(rest_gy).count() == remaining {
            chosen |= rest_gy;
        } else {
            for left in (1..=remaining).rev() {
                let step =
                    Prompt::new(Purpose::Choose).most(u16::try_from(left).unwrap_or(u16::MAX));
                let next = {
                    let (game, resolution) = run.resolving();
                    choices::pick(game, resolution, player, rest_gy, step)?
                };
                chosen |= Bitboard::single(next);
                rest_gy &= !Bitboard::single(next);
            }
        }
        chosen
    };
    let outcome = Outcome::acted_on(run.state(), chosen);
    run.carry_out_after(outcome, rest)?;
    Ok(())
}

/// Partitions graveyard `cards` into one bitboard per distinct graveyard (by owner, or one
/// shared graveyard when cards have no owner in shared-deck play).
fn graveyard_groups<L: Layout>(s: &State<L>, cards: Bitboard<L::Slot>) -> Vec<Bitboard<L::Slot>> {
    let mut groups: Vec<(Option<Seat>, Bitboard<L::Slot>)> = Vec::new();
    for slot in s.unstacked(cards).sorted(|slot| slot) {
        let owner = s.object(slot).owner();
        if let Some((_, gy)) = groups.iter_mut().find(|(who, _)| *who == owner) {
            *gy |= Bitboard::single(slot);
        } else {
            groups.push((owner, Bitboard::single(slot)));
        }
    }
    groups.into_iter().map(|(_, gy)| gy).collect()
}

fn is_opponent_gains_life(each: &Effect) -> bool {
    matches!(
        each,
        Effect::Sequence([
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Opponent,
                among: None,
            },
            Effect::GainLife {
                player: Players::Chosen,
                ..
            },
        ])
    )
}

fn added_counter_kind(each: &Effect) -> Option<CounterKind> {
    if let Effect::Sequence(
        [
            Effect::Choose {
                optional: false,
                hidden: false,
                ..
            },
            Effect::AddCounters {
                objects: Objects::Those,
                kind,
                ..
            },
        ],
    ) = each
    {
        Some(*kind)
    } else {
        None
    }
}

/// Whether any permanent in `about` has a [`TriggerEvent::CumulativeUpkeepPaid`] ability that
/// reads [`PaidAmount::UpkeepManaSpent`].
fn reads_upkeep_mana_colors<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    about: Bitboard<L::Slot>,
) -> bool {
    for slot in about.one_per_stack().sorted(|slot| slot) {
        for (_, ability) in s.abilities(t, slot) {
            if ability
                .trigger()
                .is_some_and(|tr| tr.event == TriggerEvent::CumulativeUpkeepPaid)
                && upkeep_mana_colors(ability).is_some()
            {
                return true;
            }
        }
    }
    false
}

/// The colors an ability asks for via [`PaidAmount::UpkeepManaSpent`], if any.
fn upkeep_mana_colors(ability: &Ability) -> Option<Colors> {
    let mut found = None;
    ability.walk(&mut |node| {
        if let Node::Amount(Amount::Paid(PaidAmount::UpkeepManaSpent(colors))) = node {
            found = Some(*colors);
        }
    });
    found
}

/// Queues every triggered ability on this permanent that waits for `event`, its cumulative upkeep
/// being paid with the mana `spent` or not being paid by `player`.
fn queue_paid<L: Layout>(
    run: &mut Run<'_, '_, L>,
    event: TriggerEvent,
    player: Seat,
    spent: [L::Mana; mana::KINDS],
) -> Result<(), Full> {
    let permanents = run.permanents(Objects::This);
    let (game, _) = run.resolving();
    let (s, t) = (&mut *game.state, game.table);
    let mut pending = Vec::new();
    for slot in permanents.slots().one_per_stack().sorted(|slot| slot) {
        let source = s.object_ref(slot);
        let controller = s.derived(slot).controller;
        for (index, ability) in s.abilities(t, slot) {
            // "Whenever you pay" is about its controller, who may have changed since the upkeep
            // ability of the player paying triggered.
            if !ability
                .trigger()
                .is_some_and(|tr| tr.event == event && s.is_for(&tr.whose, player, controller))
            {
                continue;
            }
            let Some((definition, origin)) = crate::casting::ability_origin(s, t, slot, index)
            else {
                continue;
            };
            let (card, face) = definition.record(t);
            let amount = match upkeep_mana_colors(ability) {
                Some(colors) => {
                    let mut total: u64 = 0;
                    for (mana, color) in [
                        (ManaColor::White, Colors::WHITE),
                        (ManaColor::Blue, Colors::BLUE),
                        (ManaColor::Black, Colors::BLACK),
                        (ManaColor::Red, Colors::RED),
                        (ManaColor::Green, Colors::GREEN),
                    ] {
                        if colors.contains(color) {
                            total = total.saturating_add(spent[mana.index()].to_u64());
                        }
                    }
                    L::Count::try_from_u64(total).ok_or(Full::here())?
                }
                None => L::Count::ZERO,
            };
            // The permanent is sacrificed before the trigger is put on the stack, so an X that
            // counts its counters is settled now: "the effect uses the object's last known
            // information" (see CR 608.2h). The stack shows it from the entry alone.
            let x = (event == TriggerEvent::CumulativeUpkeepUnpaid)
                .then(|| ability.counted_x())
                .flatten();
            pending.push((
                x,
                PendingTrigger {
                    of: AbilityRef {
                        source: Some(source),
                        card,
                        face,
                        ability: origin.into(),
                        controller: controller.into(),
                    },
                    info: TriggerInfo::new(Some(source), player, amount),
                    words: None,
                    batch: Default::default(),
                },
            ));
        }
    }
    for (x, mut trigger) in pending {
        if let Some(x) = x {
            trigger.info.amount = run.scene().amount(x)?;
        }
        run.resolving().0.state.queue_trigger(trigger)?;
    }
    Ok(())
}
