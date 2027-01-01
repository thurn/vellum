//! Fight ([`vellum_card::Effect::Fight`]): two creatures deal damage equal to their power to each
//! other. [`vellum_card::Effect::MutualDamage`] deals the same way without being a fight.
//!
//! Implements: CR 701.14

mod by_each;
mod to_any;

use vellum_card::{Objects, Recipients, Stat, Types};
use vellum_kernel::memos::Met;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::combat::damage;
use crate::combat::damage::excess::Excess;
use crate::combat::damage::{Gathered, OneGain};
use crate::fixed::Full;
use crate::game::Game;
use crate::game::life;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::damage::limited::Dealing;
use crate::replacement::event::{Dealers, EventKind, MatchedEvent, Recipient};
use crate::replacement::{Preventable, Prevented};
use crate::stack::trigger;
use crate::stack::trigger::damage::{AtOnce, SourceTotal};
use crate::state::ObjectRef;
use crate::table::Capability;
use crate::zones::tokens::stack::split_one;

/// "[First] fights [second]" ([CR 701.14a]): "A spell or ability may instruct a creature to fight
/// another creature or it may instruct two creatures to fight each other. Each of those creatures
/// deals damage equal to its power to the other creature."
///
/// Each operand names one creature on the battlefield, or neither fights ([CR 701.14b]): "If one
/// or both creatures instructed to fight are no longer on the battlefield or are no longer
/// creatures, neither of them fights or deals damage. If one or both creatures are illegal
/// targets for a resolving spell or ability that instructs them to fight, neither of them fights
/// or deals damage." An illegal target names nothing (see CR 608.2b).
///
/// Both powers are read before either creature is dealt damage, so damage that changes power
/// cannot change the other half, and the two are dealt as one event (the instruction's events
/// are kept together, [`super::run`]'s `at_once`). A creature that fights itself is dealt twice
/// its power at once ([CR 701.14c]): "If a creature fights itself, it deals damage to itself
/// equal to twice its power." The damage isn't combat damage ([CR 701.14d]): "The damage dealt
/// when a creature fights isn't combat damage." Abilities that trigger as a creature fights hear
/// each creature once the damage is dealt, and nothing when neither fights ([`offer_fight`]).
///
/// [CR 701.14a]: https://yawgatog.com/resources/magic-rules/#R70114a
/// [CR 701.14b]: https://yawgatog.com/resources/magic-rules/#R70114b
/// [CR 701.14c]: https://yawgatog.com/resources/magic-rules/#R70114c
/// [CR 701.14d]: https://yawgatog.com/resources/magic-rules/#R70114d
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &vellum_card::Effect,
) -> Result<Outcome<L>, Full> {
    // A fight deals power and is heard as one; "each deals damage equal to its [stat] to the
    // other" is not a fight.
    let (first, second, stat) = if let vellum_card::Effect::Fight(first, second) = *effect {
        (first, second, None)
    } else if let vellum_card::Effect::MutualDamage {
        first,
        second,
        stat,
    } = *effect
    {
        (first, second, Some(stat))
    } else {
        return Ok(Outcome::NOTHING);
    };
    let Some((a, b)) = pair(run, first, second) else {
        return Ok(Outcome::NOTHING);
    };
    fight_slots(run, a, b, stat)
}

/// The creatures `first` and `second` name to fight each other, each naming one. "Those creatures
/// fight each other", of the two targets of one instance of the word "target" or of the creatures the
/// instruction before chose, names both twice: they are the two, and with one of them gone, an
/// illegal target or never chosen there is no fight.
fn pair<L: Layout>(
    run: &Run<'_, '_, L>,
    first: Objects,
    second: Objects,
) -> Option<(L::Slot, L::Slot)> {
    if first == second && (first == Objects::Those || run.names_several_targets(first)) {
        let mut both = run.permanents(first).slots();
        if run.state().each_token(both).count() != 2 {
            return None;
        }
        let a = both.min(|slot| slot)?;
        both.remove(a);
        // Two tokens of one stack fight each other: each is split off in turn.
        let b = both.min(|slot| slot).unwrap_or(a);
        let creature = |slot| run.state().derived(slot).types.contains(Types::CREATURE);
        return (creature(a) && creature(b)).then_some((a, b));
    }
    Some((fighter(run, first)?, fighter(run, second)?))
}

/// Has two creatures already identified on the battlefield fight each other ([CR 701.14a]).
/// Used by instructions that put both creatures onto the battlefield and then make them fight
/// without targeting either one. Refreshes layers first so static type-changing effects apply
/// before checking whether both objects are still creatures ([CR 701.14b]).
///
/// [CR 701.14a]: https://yawgatog.com/resources/magic-rules/#R70114a
/// [CR 701.14b]: https://yawgatog.com/resources/magic-rules/#R70114b
pub(crate) fn fight_pair<L: Layout>(
    run: &mut Run<'_, '_, L>,
    a: ObjectRef<L>,
    b: ObjectRef<L>,
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (&*game.state, game.table);
    if !s.is_current(a)
        || !s.is_current(b)
        || s.permanent_at(a.slot).is_none()
        || s.permanent_at(b.slot).is_none()
        || !s.types(t, a.slot).contains(Types::CREATURE)
        || !s.types(t, b.slot).contains(Types::CREATURE)
    {
        return Ok(Outcome::NOTHING);
    }
    fight_slots(run, a.slot, b.slot, None)
}

fn fight_slots<L: Layout>(
    run: &mut Run<'_, '_, L>,
    a: L::Slot,
    b: L::Slot,
    stat: Option<Stat>,
) -> Result<Outcome<L>, Full> {
    // One creature fights, not every token of the stack it is in.
    let game = run.game();
    let one = split_one(game.state, game.sink, a)?;
    let (a, b) = if a == b {
        (one, one)
    } else {
        (one, split_one(game.state, game.sink, b)?)
    };
    let table = run.game().table;
    let read = stat.unwrap_or(Stat::Power);
    let power = |slot| run.state().filter_stat(table, slot, read).max(0);
    let mut fought = Bitboard::single(a);
    fought.insert(b);
    let s = run.state();
    let (Some(first), Some(second)) = (s.permanent_at(a), s.permanent_at(b)) else {
        unreachable!("a fighter is on the battlefield");
    };
    let (first, second) = (first.into(), second.into());
    let (from_first, from_second) = (power(a), power(b));
    let mut excess = Excess::new(run.game().table);
    let mut gathered = gathered(run);
    // Counters that an ability puts or removes for the damage it prevents wait for both halves.
    let mut prevented = crate::replacement::Prevented::while_replacing(run.game());
    if a != b {
        let (to_second, to_first) = (count::<L>(from_first)?, count::<L>(from_second)?);
        let halves = [
            (first, Recipient::Permanent(second), to_second, 1),
            (second, Recipient::Permanent(first), to_first, 1),
        ];
        expect_all(&mut gathered, &halves);
        share_limited(run, &mut gathered, &mut prevented, &halves)?;
    }
    let mut deal = |source, to, amount| -> Result<DealtOnce<L>, Full> {
        let game = run.game();
        let to = Recipient::Permanent(to);
        let mut total = SourceTotal::new(source);
        if let Some(gathered) = &mut gathered {
            let (dealt, to) = gathered.add(game, source, to, amount, 1, Preventable::Yes)?;
            gathered.note_total(&mut total, to, dealt)?;
            return Ok((to, dealt, total));
        }
        let lethal = excess.lethal(game.state, game.table, source, to);
        let (dealt, to, _) =
            damage::dealt(game, source, to, amount, false, false, prevented.as_mut())?;
        excess.note(lethal, dealt, to)?;
        total.add(to, dealt, Dealers::ONE)?;
        Ok((to, dealt, total))
    };
    let mut to_players = PlayerSet::NOBODY;
    // The outcome names the two that fight, whatever else is dealt part of their damage.
    let mut elsewhere = Bitboard::EMPTY;
    let dealt = if a == b {
        let dealt = deal(first, first, count::<L>(from_first.saturating_mul(2))?)?;
        if let Some(mut gathered) = gathered {
            gathered.note_parted(&mut elsewhere, &mut to_players);
            gathered.deal_of_several(run.game(), &mut excess, None)?;
        }
        damage::note_player::<L>(&mut to_players, dealt.1, dealt.0);
        damage::dealt_in_all(run.game(), &dealt.2)?;
        dealt.1.to_u64()
    } else {
        let (to_second, to_first) = (count::<L>(from_first)?, count::<L>(from_second)?);
        let one = deal(first, second, to_second)?;
        let other = deal(second, first, to_first)?;
        let (to_other, to_one) = (one.1.to_u64(), other.1.to_u64());
        if let Some(mut gathered) = gathered {
            gathered.note_parted(&mut elsewhere, &mut to_players);
            gathered.deal_of_several(run.game(), &mut excess, None)?;
        }
        for (to, dealt, total) in [one, other] {
            damage::note_player::<L>(&mut to_players, dealt, to);
            damage::dealt_in_all(run.game(), &total)?;
        }
        to_other.saturating_add(to_one)
    };
    if let Some(prevented) = prevented {
        prevented.put(run.game())?;
    }
    excess.keep(run);
    if stat.is_none() && run.game().table.tallies().met().contains(&Met::Fought) {
        note_fight(run, fought)?;
    }
    if stat.is_none() && run.game().table.listens_anywhere().hears(EventKind::Fights) {
        offer_fight(run, fought)?;
        let game = run.game();
        if game.table.can(Capability::WatchesCreaturesTogether) {
            trigger::together::match_together(game.state, game.table, EventKind::Fights, fought)?;
        }
    }
    run.dealt_to_players(to_players);
    Outcome::of(fought, u32::try_from(dealt).map_err(|_| Full::here())?)
}

/// What one source dealt, how much of it, and all of it for the triggers that count it.
type DealtOnce<L> = (Recipient<L>, <L as Layout>::Count, SourceTotal<L>);

/// Has each creature in `fought` remember that it fought this turn
/// ([`vellum_card::Condition::FoughtThisTurn`]), even if it dealt no damage (see CR 701.14a). Out of
/// line: only a game with a card that asks comes here.
#[cold]
#[inline(never)]
fn note_fight<L: Layout>(run: &mut Run<'_, '_, L>, fought: Bitboard<L::Slot>) -> Result<(), Full> {
    let game = run.game();
    for slot in game
        .state
        .in_game_order(game.table, fought)?
        .iter()
        .copied()
    {
        game.state.note_met_by_all(game.table, slot, Met::Fought)?;
    }
    Ok(())
}

/// Offers the fight to the abilities that trigger as a creature fights: once for each creature in
/// `fought`, so once for one that fought itself. A creature fights even if it dealt no damage or
/// its damage was prevented (see CR 701.14a), and still does if the damage it was dealt will
/// destroy it, since state-based actions are checked later.
#[cold]
#[inline(never)]
fn offer_fight<L: Layout>(run: &mut Run<'_, '_, L>, fought: Bitboard<L::Slot>) -> Result<(), Full> {
    let game = run.game();
    for slot in (game.state.in_game_order(game.table, fought)?)
        .iter()
        .copied()
    {
        let object = game.state.object_ref(slot);
        trigger::match_built(game.state, game.table, &MatchedEvent::Fights { object })?;
    }
    Ok(())
}

/// Offers what `source`, or the tokens `dealers` of its stack, dealt to the one recipient it damaged
/// to the triggers that count what a source deals at one time ([`damage::dealt_in_all`]).
fn deal_total<L: Layout>(
    run: &mut Run<'_, '_, L>,
    source: ObjectRef<L>,
    dealers: Dealers<L>,
    (to, dealt): (Recipient<L>, L::Count),
) -> Result<(), Full> {
    let mut total = SourceTotal::new(source);
    total.add(to, dealt, dealers)?;
    damage::dealt_in_all(run.game(), &total)
}

/// An empty list for damage that several sources deal at the same time, in a game with a card that
/// grants a replacement of damage: one source's lifelink may change which permanents have it, and
/// the other's damage is dealt as though it had not yet ([`Gathered`]).
fn gathered<L: Layout>(run: &mut Run<'_, '_, L>) -> Option<Box<Gathered<L>>> {
    let game = run.game();
    if game.table().can(Capability::GatherDamage) {
        return Gathered::while_redirecting(game, false);
    }
    None
}

/// Deals the damage of several sources that was `gathered`, then offers what each dealt in all,
/// its `totals`, to the triggers that count it. Returns the excess damage, for a caller that keeps it.
fn deal_gathered<L: Layout>(
    run: &mut Run<'_, '_, L>,
    gathered: &mut Gathered<L>,
    totals: Vec<SourceTotal<L>>,
    at_once: &mut AtOnce<L>,
) -> Result<Excess<L>, Full> {
    let mut excess = Excess::new(run.game().table);
    gathered.deal_of_several(run.game(), &mut excess, Some(at_once))?;
    for total in totals {
        damage::dealt_in_all(run.game(), &total)?;
    }
    Ok(excess)
}

/// Notes the damage `dealt` at one time in the list that gathers it ([`Gathered::expects`]).
fn expect_all<L: Layout>(gathered: &mut Option<Box<Gathered<L>>>, dealt: &[Dealing<L>]) {
    if let Some(gathered) = gathered {
        for &(source, to, n, tokens) in dealt {
            gathered.expects(source, to, n, tokens);
        }
    }
}

/// The lists that replace the damage dealt at one time.
type Lists<L> = (Option<Box<Gathered<L>>>, Option<Prevented<L>>);

/// [`Lists`] for permanents that each deal damage to themselves, once each shield or redirection of a
/// limited amount is shared out among them ([`share_limited`]).
fn lists_for_themselves<L: Layout>(
    run: &mut Run<'_, '_, L>,
    hits: &[(ObjectRef<L>, L::Count)],
) -> Result<Lists<L>, Full> {
    let (mut gathered, mut prevented) = (gathered(run), Prevented::while_replacing(run.game()));
    if run.state().has_damage_effects() {
        let dealt: Vec<Dealing<L>> = (hits.iter())
            .map(|&(source, n)| (source, Recipient::Permanent(source), n, 1))
            .collect();
        share_limited(run, &mut gathered, &mut prevented, &dealt)?;
    }
    Ok((gathered, prevented))
}

/// Asks how each shield or redirection of a limited amount is shared out among the damage `dealt` at
/// one time, before any of it is dealt, in the list that will replace it
/// ([`Prevented::share_limited`]).
fn share_limited<L: Layout>(
    run: &mut Run<'_, '_, L>,
    gathered: &mut Option<Box<Gathered<L>>>,
    prevented: &mut Option<Prevented<L>>,
    dealt: &[Dealing<L>],
) -> Result<(), Full> {
    let mut dealt = dealt.iter().copied();
    if let Some(gathered) = gathered {
        gathered.share_limited(run.game(), Preventable::Yes, &mut dealt)
    } else if let Some(prevented) = prevented {
        prevented.share_limited(run.game(), (false, Preventable::Yes), &mut dealt)
    } else {
        Ok(())
    }
}

impl<L: Layout> Run<'_, '_, L> {
    /// The creatures that would fight, for the question of a "you may have [first] fight
    /// [second]": none when either side names no creature on the battlefield, since then
    /// neither fights (see CR 701.14b).
    pub(crate) fn fighters(&self, first: Objects, second: Objects) -> Bitboard<L::Slot> {
        pair(self, first, second).map_or(Bitboard::EMPTY, |(a, b)| {
            let mut fighters = Bitboard::single(a);
            fighters.insert(b);
            fighters
        })
    }

    /// Whether `objects` is several targets chosen for one spec, legal or not.
    fn names_several_targets(&self, objects: Objects) -> bool {
        let Objects::Target(ix) = objects else {
            return false;
        };
        let targets = self.resolution().entry.targets.as_slice();
        (targets.iter().filter(|target| target.spec() == ix)).count() > 1
    }
}

/// The one creature on the battlefield that `objects` names, if it names exactly one.
fn fighter<L: Layout>(run: &Run<'_, '_, L>, objects: Objects) -> Option<L::Slot> {
    let slot = run.sole_permanent(objects)?;
    run.state()
        .derived(slot)
        .types
        .contains(Types::CREATURE)
        .then_some(slot)
}

/// `amount` of damage as the layout's count.
fn count<L: Layout>(amount: i64) -> Result<L::Count, Full> {
    L::Count::try_from_i64(amount).ok_or(Full::here())
}

/// The damage that permanents deal by [`vellum_card::DamageInstruction::DealDamageFrom`] ([`deal_from`]) or
/// [`vellum_card::DamageInstruction::DealDamageToThemselves`] ([`deal_to_themselves`]).
pub(crate) fn deal<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &vellum_card::Effect,
) -> Result<Outcome<L>, Full> {
    if let vellum_card::Effect::Damage(vellum_card::DamageInstruction::DealDamageToThemselves(
        objects,
    )) = *effect
    {
        return deal_to_themselves(run, objects);
    }
    if let vellum_card::Effect::Damage(vellum_card::DamageInstruction::DealDamageByEach(
        from,
        to,
        amount,
    )) = *effect
    {
        return by_each::deal(run, from, to, amount);
    }
    let &vellum_card::Effect::Damage(vellum_card::DamageInstruction::DealDamageFrom {
        from,
        to,
        amount,
    }) = effect
    else {
        return Ok(Outcome::NOTHING);
    };
    deal_from(run, from, to, amount)
}

/// "Each creature deals damage to itself equal to its power" (see [CR 120.2b]): "The spell or
/// ability will specify which object deals that damage." Each of `objects` on the battlefield is
/// the source of damage to itself alone. The powers are all read before any damage is dealt, and
/// the life that lifelink gives is gained once all of it is: a creature whose power or lifelink
/// depends on its controller's life deals its damage as it was before.
///
/// [CR 120.2b]: https://yawgatog.com/resources/magic-rules/#R1202b
#[cold]
#[inline(never)]
fn deal_to_themselves<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    damage::keep_counters(game.state, game.sink);
    let done = deal_each_to_itself(run, objects);
    damage::put_kept_counters(run.game(), done)
}

/// [`deal_to_themselves`], but for the counters that infect and wither put, which it keeps.
fn deal_each_to_itself<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    use crate::layout::Queue;
    let mut hits = L::Queue::<_, 8>::default();
    let mut sources = run.permanents(objects);
    while let Some(source) = run.state().next_permanent(&mut sources) {
        let power = run.state().derived(source.slot()).power.to_i64().max(0);
        hits.push((ObjectRef::from(source), count::<L>(power)?))?;
    }
    let mut damaged = Bitboard::EMPTY;
    let mut to_players = PlayerSet::NOBODY;
    let mut total = L::Count::default();
    let mut at_once = begin_at_once(run, hits.as_slice().len());
    let (mut gathered, mut prevented) = lists_for_themselves(run, hits.as_slice())?;
    let mut totals = Vec::new();
    // Each source with lifelink, how many tokens it stands for, who gains its life, and how much.
    let mut gains = Vec::new();
    for &(source, n) in hits.as_slice() {
        let itself = Recipient::Permanent(source);
        let mut of_source = SourceTotal::new(source);
        let game = run.game();
        let (dealt, to) = if let Some(gathered) = &mut gathered {
            // Gathered damage is noted as it is dealt instead ([`Gathered::deal_of_several`]).
            let (dealt, to) = gathered.add(game, source, itself, n, 1, Preventable::Yes)?;
            gathered.note_total(&mut of_source, to, dealt)?;
            (dealt, to)
        } else {
            at_once.before(game.state, game.table, source, itself);
            let together = prevented.as_mut();
            let (dealt, to, _, lifelink) = damage::dealt_gaining::<L, false>(
                game,
                source,
                itself,
                n,
                false,
                Preventable::Yes,
                false,
                together,
            )?;
            let game = run.game();
            at_once.add(game.state, game.table, source, to, dealt)?;
            if let Some(controller) = lifelink {
                let tokens = damage::tokens_of(game.state, source);
                gains.push((source, controller, dealt, tokens));
            }
            // Each token of a stack deals as much to itself.
            let tokens = damage::tokens_of(run.state(), source);
            let all = dealt.to_u64().saturating_mul(tokens);
            let all = L::Count::try_from_u64(all).ok_or_else(Full::here)?;
            of_source.add(to, all, Dealers::of(tokens, dealt.to_u64()))?;
            (dealt, to)
        };
        totals.push(of_source);
        total = with_dealt(run.state(), total, (to, dealt))?;
        damage::note_player::<L>(&mut to_players, dealt, to);
        if let Recipient::Permanent(permanent) = to
            && !dealt.is_zero()
        {
            damaged.insert(permanent.slot);
        }
    }
    if let Some(mut gathered) = gathered {
        gathered.note_parted(&mut damaged, &mut to_players);
        let noted = std::cell::RefCell::new(&mut at_once);
        gathered.deal(
            run.game(),
            |game, row| {
                (noted.borrow_mut()).before(game.state(), game.table(), row.source, row.to);
            },
            |game, row, lifelink, ()| {
                (noted.borrow_mut()).add(game.state, game.table, row.source, row.to, row.amount)?;
                if let Some(controller) = lifelink {
                    // One source may have dealt part of its damage to another recipient.
                    let mut same = gains.iter_mut();
                    if let Some((.., total, _)) = same.find(|(from, ..)| *from == row.source) {
                        *total = total.checked_add(row.amount).ok_or_else(Full::here)?;
                    } else {
                        let tokens = damage::tokens_of(game.state, row.source);
                        gains.push((row.source, controller, row.amount, tokens));
                    }
                }
                Ok(())
            },
        )?;
    }
    for total in totals {
        damage::dealt_in_all(run.game(), &total)?;
    }
    // See CR 702.15e: each source with lifelink, and each token of a stack, is a life gain event of
    // its own.
    for (_, controller, dealt, tokens) in gains {
        let events = L::Count::try_from_u64(tokens).ok_or_else(Full::here)?;
        let life = vellum_kernel::Number::checked_mul(dealt, events)
            .and_then(L::Count::to_layout)
            .ok_or_else(Full::here)?;
        if tokens > 1 {
            life::gain_apart(run.game(), controller, life, events)?;
        } else {
            life::gain(run.game(), controller, life)?;
        }
    }
    if let Some(prevented) = prevented {
        prevented.put(run.game())?;
    }
    offer_at_once(run, at_once)?;
    run.dealt_to_players(to_players);
    Ok(Outcome::of_count(damaged, total))
}

/// The instruction names the sources (see [CR 120.2b]): "The spell or ability will
/// specify which object deals that damage." Read their powers before applying any
/// damage. The instruction groups the events just as it does for a fight, but only
/// the named sources deal damage, and a missing source doesn't stop the others.
///
/// [CR 120.2b]: https://yawgatog.com/resources/magic-rules/#R1202b
/// [`DamageInstruction::DealDamageFrom`](vellum_card::DamageInstruction::DealDamageFrom): each permanent in `from`
/// deals damage to `to` (see [CR 120.2b]): "Damage may be dealt as an effect of a spell or
/// ability." One permanent alone is the bite most cards print.
///
/// [CR 120.2b]: https://yawgatog.com/resources/magic-rules/#R1202b
fn deal_from<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: &'static Recipients,
    amount: vellum_card::Amount,
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    damage::keep_counters(game.state, game.sink);
    let done = deal_from_each(run, from, to, amount);
    damage::put_kept_counters(run.game(), done)
}

/// [`deal_from`], but for the counters that infect and wither put, which it keeps.
fn deal_from_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: &'static Recipients,
    amount: vellum_card::Amount,
) -> Result<Outcome<L>, Full> {
    let to = match *to {
        Recipients::Permanents(objects) => objects,
        Recipients::Players(_)
        | Recipients::Both(..)
        | Recipients::AttackedBy(_)
        | Recipients::PlayersWho(..)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => {
            return to_any::deal_from_to_any(run, from, *to, amount);
        }
    };
    let mut targets = run.permanents(to);
    let Some(target) = run.state().next_permanent(&mut targets) else {
        return Ok(Outcome::NOTHING);
    };
    let mut sources = run.permanents(from);
    // "It deals damage equal to its power to each other creature" names several recipients, and
    // each of them is dealt the whole amount.
    let several = run.state().next_permanent(&mut targets).is_some();
    if several || sources.is_empty() && run.scene().source_elsewhere(from).is_some() {
        return to_any::deal_from_to_any(run, from, Recipients::Permanents(to), amount);
    }
    let mut hits = L::Queue::<_, 8>::default();
    while let Some(source) = run.state().next_permanent(&mut sources) {
        let n = if amount == vellum_card::Amount::Power(from) {
            count::<L>(run.state().derived(source.slot()).power.to_i64().max(0))?
        } else {
            run.scene().amount(amount)?
        };
        hits.push((source.slot(), n))?;
    }
    let mut total = L::Count::default();
    let mut shielded = false;
    let mut to_players = PlayerSet::NOBODY;
    let mut prevented = crate::replacement::Prevented::while_replacing(run.game());
    let mut at_once = begin_at_once(run, hits.as_slice().len());
    let mut gathered = gathered(run);
    let mut excess = Excess::new(run.game().table);
    let mut totals = Vec::new();
    let mut each: Vec<Dealing<L>> = Vec::new();
    if gathered.is_some() || run.state().has_damage_effects() {
        for &(slot, n) in hits.as_slice() {
            let source = run.state().object_ref(slot);
            let tokens = sources_of(run.state(), from, source);
            each.push((source, Recipient::Permanent(target.into()), n, tokens));
        }
    }
    expect_all(&mut gathered, &each);
    share_limited(run, &mut gathered, &mut prevented, &each)?;
    for &(slot, n) in hits.as_slice() {
        let Some(source) = run.state().permanent_at(slot) else {
            continue;
        };
        let to = Recipient::Permanent(target.into());
        let game = run.game();
        let tokens = sources_of(game.state, from, source.into());
        // Gathered damage is noted as it is dealt instead ([`Gathered::deal_of_several`]).
        if let Some(gathered) = &mut gathered {
            let (dealt, to) = gathered.add(game, source.into(), to, n, tokens, Preventable::Yes)?;
            damage::note_player::<L>(&mut to_players, dealt, to);
            total = with_dealt(run.state(), total, (to, dealt))?;
            let mut of_source = SourceTotal::new(source.into());
            gathered.note_total(&mut of_source, to, dealt)?;
            totals.push(of_source);
            continue;
        }
        at_once.before(game.state, game.table, source.into(), to);
        let lethal = excess.lethal(game.state, game.table, source.into(), to);
        let together = prevented.as_mut();
        let ((dealt, to, shield), dealers) = if L::Multiplicity::SUPPORTED && tokens > 1 {
            dealt_by_stack(game, source.into(), to, n, tokens, shielded, together)?
        } else {
            let dealt = damage::dealt(game, source.into(), to, n, false, shielded, together)?;
            (dealt, Dealers::ONE)
        };
        excess.note(lethal, dealt, to)?;
        damage::note_player::<L>(&mut to_players, dealt, to);
        // What shield counters another permanent, dealt the damage instead, has lost is kept
        // with what was prevented.
        shielded |= shield && to == Recipient::Permanent(target.into());
        total = with_dealt(run.state(), total, (to, dealt))?;
        let game = run.game();
        at_once.add(game.state, game.table, source.into(), to, dealt)?;
        deal_total(run, source.into(), dealers, (to, dealt))?;
    }
    let mut damaged = Bitboard::single(target.slot());
    if let Some(mut gathered) = gathered {
        gathered.note_parted(&mut damaged, &mut to_players);
        excess = deal_gathered(run, &mut gathered, totals, &mut at_once)?;
    }
    excess.keep(run);
    if let Some(prevented) = prevented {
        prevented.put(run.game())?;
    }
    offer_at_once(run, at_once)?;
    run.dealt_to_players(to_players);
    Ok(Outcome::of_count(damaged, total))
}

/// A set named by a filter includes every token of a stack, as do the creatures tapped
/// this way, since a stack is tapped whole. An ability's own "this" is one token
/// (see CR 120.2b, "The spell or ability will specify which object deals that damage.").
fn sources_of<L: Layout>(
    state: &crate::state::State<L>,
    from: Objects,
    source: ObjectRef<L>,
) -> u64 {
    if matches!(from, Objects::All { .. } | Objects::Tapped) {
        damage::tokens_of(state, source)
    } else {
        1
    }
}

/// `total` and the noncombat damage `dealt` to `to`, to each token of a stack.
fn with_dealt<L: Layout>(
    s: &crate::state::State<L>,
    total: L::Count,
    (to, dealt): (Recipient<L>, L::Count),
) -> Result<L::Count, Full> {
    let all = damage::to_each_token(s, to, dealt, false);
    total.checked_add(all).ok_or_else(Full::here)
}

/// What [`damage::dealt`] returns, and which tokens of the source's stack dealt it.
type DealtByStack<L> = ((<L as Layout>::Count, Recipient<L>, bool), Dealers<L>);

/// The damage that a stack of `tokens` identical tokens deals, `each` of them a source of its
/// own (see [CR 120.2b]): "The spell or ability will specify which object deals that damage."
/// Each token with lifelink that dealt damage is a life gain event of its own (see CR 702.15e).
///
/// [CR 120.2b]: https://yawgatog.com/resources/magic-rules/#R1202b
#[cold]
#[inline(never)]
fn dealt_by_stack<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    each: L::Count,
    tokens: u64,
    shielded: bool,
    together: Option<&mut crate::replacement::Prevented<L>>,
) -> Result<DealtByStack<L>, Full> {
    let ((dealt, to, shield, lifelink), dealers) = damage::dealt_stacked::<L, false>(
        game, source, to, each, tokens, false, shielded, together,
    )?;
    if let Some(controller) = lifelink
        && !dealt.is_zero()
    {
        let dealt = damage::to_each_token(game.state(), to, dealt, false);
        let life = dealt.to_layout().ok_or_else(Full::here)?;
        let events = L::Count::try_from_u64(dealers.tokens()).ok_or_else(Full::here)?;
        life::gain_apart(game, controller, life, events)?;
    }
    Ok(((dealt, to, shield), dealers))
}

/// `source` deals each of `shares` to its permanent, all at the same time (see
/// [CR 120.2b](https://yawgatog.com/resources/magic-rules/#R1202b)): "Damage may be dealt as an
/// effect of a spell or ability. The spell or ability will specify which object deals that
/// damage." It is one source, so lifelink gains its life once for all of it. The outcome is the
/// permanents dealt damage and how much.
pub(crate) fn deal_shares<L: Layout>(
    run: &mut Run<'_, '_, L>,
    source: ObjectRef<L>,
    shares: &[(ObjectRef<L>, L::Count)],
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    damage::keep_counters(game.state, game.sink);
    let done = deal_each_share(run, source, shares);
    damage::put_kept_counters(run.game(), done)
}

/// [`deal_shares`], but for the counters that infect and wither put, which it keeps.
#[cold]
#[inline(never)]
fn deal_each_share<L: Layout>(
    run: &mut Run<'_, '_, L>,
    source: ObjectRef<L>,
    shares: &[(ObjectRef<L>, L::Count)],
) -> Result<Outcome<L>, Full> {
    let (mut damaged, mut to_players) = (Bitboard::EMPTY, PlayerSet::NOBODY);
    let mut at_once = begin_at_once(run, 1);
    // Gathered damage is noted as it is dealt instead ([`Gathered::deal_of_several`]).
    let notes = !run.game().table.can(Capability::GatherDamage);
    let mut gain = OneGain::new(run.game());
    let mut each =
        (shares.iter()).map(|&(permanent, n)| (source, Recipient::Permanent(permanent), n, 1));
    gain.share_limited(run.game(), Preventable::Yes, &mut each)?;
    for &(permanent, n) in shares {
        let to = Recipient::Permanent(permanent);
        let game = run.game();
        if notes {
            at_once.before(game.state, game.table, source, to);
        }
        let (dealt, to) = gain.deal(game, source, to, n)?;
        if notes {
            let game = run.game();
            at_once.add(game.state, game.table, source, to, dealt)?;
        }
        if let Recipient::Permanent(permanent) = to
            && !dealt.is_zero()
        {
            damaged.insert(permanent.slot);
        }
    }
    gain.note_parted(&mut damaged, &mut to_players);
    let total = gain.dealt();
    let prevented = gain.take_prevented();
    let gathered = gain.take_gathered(run.game().table);
    let totals: Vec<_> = if gathered.is_some() {
        gain.take_total().into_iter().collect()
    } else {
        Vec::new()
    };
    let mut excess = Excess::new(run.game().table);
    gain.gain(run.game(), &mut excess)?;
    if let Some(mut gathered) = gathered {
        deal_gathered(run, &mut gathered, totals, &mut at_once)?;
    }
    if let Some(prevented) = prevented {
        prevented.put(run.game())?;
    }
    offer_at_once(run, at_once)?;
    Ok(Outcome::of_count(damaged, total))
}

/// Begins the damage that `sources` sources deal at once ([`AtOnce`]).
fn begin_at_once<L: Layout>(run: &mut Run<'_, '_, L>, sources: usize) -> AtOnce<L> {
    let game = run.game();
    AtOnce::begin(game.state, game.table, sources)
}

/// Offers that damage to the triggers on its recipients, once all of it is dealt.
fn offer_at_once<L: Layout>(run: &mut Run<'_, '_, L>, damage: AtOnce<L>) -> Result<(), Full> {
    let game = run.game();
    damage.offer(game.state, game.table)
}
