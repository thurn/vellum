//! One source dealing different amounts of damage to several recipients at the same time, as
//! parts an instruction names or as damage past lethal that goes to a controller.
//!
//! Implements: none. The damage module declares the rules of damage from an effect.

use vellum_card::{Amount, Objects, Recipients};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Bitboard, OneGain, Outcome, Recipient, Run, excess, note_hit, note_player, parts};
use crate::PlayerSet;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::Preventable;
use crate::state::ObjectRef;

/// The scratch list of [`instruction`] holds this many recipients in `Small` and grows in
/// `Large`.
const MOST: usize = 8;

/// [`DamageInstruction::DealDamageSplit`](vellum_card::DamageInstruction::DealDamageSplit): "This deals 5 damage to
/// target creature and X damage to that creature's controller", "target creature you control
/// deals X damage to any other target and X damage to itself". Every recipient and amount is
/// read before any damage is dealt (see [CR 608.2h]): "If an effect requires information from
/// the game (such as the number of creatures on the battlefield), the answer is determined only
/// once, when the effect is applied." An amount dealt to players is read for each of them, who
/// is "that player" in it: "damage to each player equal to the number of nonbasic lands that
/// player controls". What several parts name is dealt their sum at once, as one creature that
/// is both "any target" and one of "each creature". A recipient that is an illegal target is dealt nothing,
/// and the others are dealt theirs. A source named by a target that is illegal deals nothing.
/// The outcome is as for one amount ([`super::instruction`]).
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    amounts: &'static [(Recipients, Amount)],
) -> Result<Outcome<L>, Full> {
    each_amount(run, from, amounts, Preventable::Yes)
}

/// [`DamageInstruction::DealDamageToEach`](vellum_card::DamageInstruction::DealDamageToEach): "deals 2 damage to each
/// creature for each Aura attached to that creature". The source is the spell or ability's own.
/// Every recipient's amount is read before any damage is dealt (see [CR 608.2h]), each with that
/// permanent as the recipient, and all of it is dealt at one time. A recipient whose amount is 0
/// is dealt none.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn to_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
    amount: Amount,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let mut hits = Hits::<L>::default();
    let mut left = run.permanents(to);
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        let amount = run.amount_of_each(permanent.slot(), amount)?;
        if !amount.is_zero() {
            add::<L>(&mut hits, Recipient::Permanent(permanent.into()), amount)?;
        }
    }
    deal(run, source, &hits, Bitboard::EMPTY, Preventable::Yes)
}

/// [`DamageInstruction::DamageTargetAndCreatures`](vellum_card::DamageInstruction::DamageTargetAndCreatures): deals
/// `primary` damage to the targeted player or planeswalker and `others` damage to each creature
/// that player or that planeswalker's controller controls, all at the same time (see [CR 120.4]:
/// "Damage is processed in a four-part sequence." applied once for the whole event; see [CR 608.2b]:
/// "Illegal targets, if any, won't be affected by parts of a resolving spell's effect for which
/// they're illegal."). A planeswalker's controller is not dealt `primary`. An animated
/// planeswalker is in both sets and is dealt their sum in one event.
///
/// [CR 120.4]: https://yawgatog.com/resources/magic-rules/#R1204
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[cold]
#[inline(never)]
pub(crate) fn target_and_creatures<L: Layout>(
    run: &mut Run<'_, '_, L>,
    index: vellum_card::SpecIx,
    primary: u8,
    others: u8,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let (players, target, creatures) = run.scene().target_and_creatures_split(index);
    let mut hits = Hits::<L>::default();
    let primary = L::Count::try_from_u64(u64::from(primary)).ok_or_else(Full::here)?;
    let others = L::Count::try_from_u64(u64::from(others)).ok_or_else(Full::here)?;
    if primary.to_u64() > 0 {
        for player in run.state().players_in_turn_order(players) {
            add::<L>(&mut hits, Recipient::Player(player), primary)?;
        }
        let mut left = run.state().permanents_in(target);
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            add::<L>(&mut hits, Recipient::Permanent(permanent.into()), primary)?;
        }
    }
    if others.to_u64() > 0 {
        let mut left = run.state().permanents_in(creatures);
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            add::<L>(&mut hits, Recipient::Permanent(permanent.into()), others)?;
        }
    }
    deal(run, source, &hits, Bitboard::EMPTY, Preventable::Yes)
}

/// [`DamageInstruction::DealDamageUnpreventable`](vellum_card::DamageInstruction::DealDamageUnpreventable): "it deals 10
/// damage to that permanent or player and the damage can't be prevented". Only the damage of this
/// instruction is so (see [CR 615.12]): "Some effects state that damage “can’t be prevented.” If
/// unpreventable damage would be dealt, any applicable prevention effects are still applied to it.
/// Those effects won’t prevent any damage, but any additional effects they have will take place."
/// The proposal of the damage carries it ([`crate::replacement::Damage::preventable`]), so nothing
/// is left of it once the damage is dealt.
///
/// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
#[cold]
#[inline(never)]
pub(crate) fn unpreventable<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
    amount: Amount,
) -> Result<Outcome<L>, Full> {
    let lost = run.sum_life_lost();
    let dealt = each_amount(run, Objects::This, &[(to, amount)], Preventable::No)?;
    run.match_life_lost(lost)?;
    Ok(dealt)
}

/// [`DamageInstruction::DealDamageUnstoppable`](vellum_card::DamageInstruction::DealDamageUnstoppable): "If [this]
/// would deal damage to a creature, that damage can't be prevented or dealt instead to another
/// permanent or player" (see CR 614.9, see CR 615.12).
#[cold]
#[inline(never)]
pub(crate) fn unstoppable<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
    amount: Amount,
) -> Result<Outcome<L>, Full> {
    let lost = run.sum_life_lost();
    let amounts = [(to, amount)];
    let dealt = each_amount(run, Objects::This, &amounts, Preventable::UnlessCreature)?;
    run.match_life_lost(lost)?;
    Ok(dealt)
}

/// Deals `amounts` from `from` at the same time ([`instruction`], [`unpreventable`]).
fn each_amount<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    amounts: &[(Recipients, Amount)],
    preventable: Preventable,
) -> Result<Outcome<L>, Full> {
    let source = if from == Objects::This {
        run.resolution().needed_source()
    } else {
        let mut sources = run.permanents(from);
        run.state().next_permanent(&mut sources).map(Into::into)
    };
    let Some(source) = source else {
        return Ok(Outcome::NOTHING);
    };
    let mut hits = Hits::<L>::default();
    let damaged = Bitboard::EMPTY;
    for &(to, amount) in amounts {
        let (players, objects) = parts(run, to)?;
        if let Some(players) = players {
            for player in run.state().players_in_turn_order(players) {
                let amount = run.amount_for(player, amount)?;
                add::<L>(&mut hits, Recipient::Player(player), amount)?;
            }
        }
        if let Some(objects) = objects {
            let amount = run.scene().amount(amount)?;
            let mut left = run.permanents(objects);
            while let Some(permanent) = run.state().next_permanent(&mut left) {
                add::<L>(&mut hits, Recipient::Permanent(permanent.into()), amount)?;
            }
        }
    }
    deal(run, source, &hits, damaged, preventable)
}

/// Deals each of `hits` from `source` at the same time.
fn deal<L: Layout>(
    run: &mut Run<'_, '_, L>,
    source: ObjectRef<L>,
    hits: &Hits<L>,
    mut damaged: Bitboard<L::Slot>,
    preventable: Preventable,
) -> Result<Outcome<L>, Full> {
    let split_hits = split_for_shared_shield(run, source, hits, preventable)?;
    let hits = split_hits.as_ref().unwrap_or(hits);
    let mut to_players = PlayerSet::NOBODY;
    let mut gain = OneGain::new(run.game());
    let mut excess = excess::Excess::new(run.game().table);
    let mut each = (hits.as_slice().iter().flatten()).map(|&(to, amount)| (source, to, amount, 1));
    gain.share_limited(run.game(), preventable, &mut each)?;
    for &(to, amount) in hits.as_slice().iter().flatten() {
        let game = run.game();
        let lethal = gain.lethal(&excess, game, source, to);
        let (damage, dealt_to) = if preventable == Preventable::Yes {
            gain.deal(game, source, to, amount)?
        } else {
            gain.deal_unpreventable(game, source, to, amount, preventable)?
        };
        excess.note(lethal, damage, dealt_to)?;
        note_hit::<L>(&mut damaged, damage, dealt_to);
        note_player::<L>(&mut to_players, damage, dealt_to);
    }
    gain.note_parted(&mut damaged, &mut to_players);
    let dealt = gain.dealt();
    gain.gain(run.game(), &mut excess)?;
    excess.keep(run);
    run.dealt_to_players(to_players);
    Ok(Outcome {
        did: !to_players.is_empty(),
        ..Outcome::of_count(damaged, dealt)
    })
}

/// Splits any stacked token permanent in `hits` (up to [`super::shared_shield::ASKED_APART`])
/// when a shared prevention shield or redirection applies to it, so `Prevented::share_limited`
/// asks how the shield is divided among the individual tokens (see CR 615.7).
fn split_for_shared_shield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    source: ObjectRef<L>,
    hits: &Hits<L>,
    preventable: Preventable,
) -> Result<Option<Hits<L>>, Full> {
    use vellum_kernel::stacks::TokenMultiplicity as _;
    if !L::Multiplicity::SUPPORTED || !run.state().has_damage_effects() {
        return Ok(None);
    }
    let needs_split = hits.as_slice().iter().flatten().any(|&(to, _)| {
        let t = run.game().table;
        let s = run.state();
        super::shared_shield::needs_split(s, t, source, preventable, to)
    });
    if !needs_split {
        return Ok(None);
    }
    let mut expanded = Hits::<L>::default();
    for &(to, amount) in hits.as_slice().iter().flatten() {
        let t = run.game().table;
        let s = run.state();
        if super::shared_shield::needs_split(s, t, source, preventable, to)
            && let Recipient::Permanent(on) = to
        {
            let mut left = run.state().multiplicity(on.slot);
            while left > 1 {
                let game = run.game();
                let one = crate::zones::tokens::stack::split_one(game.state, game.sink, on.slot)?;
                let one = game.state().object_ref(one);
                add::<L>(&mut expanded, Recipient::Permanent(one), amount)?;
                left -= 1;
            }
        }
        add::<L>(&mut expanded, to, amount)?;
    }
    Ok(Some(expanded))
}

/// [`DamageInstruction::DealDamageExcess`](vellum_card::DamageInstruction::DealDamageExcess): "This deals X damage to
/// target creature. Excess damage is dealt to that creature's controller instead." What is lethal
/// is read before any damage is dealt, and the two parts are dealt at the same time (see
/// [CR 120.4a]): "the damage event is modified accordingly." A permanent with nothing lethal
/// to read, being neither a creature, a planeswalker nor a battle, is dealt all of it.
///
/// [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
#[cold]
#[inline(never)]
pub(crate) fn excess_to_controller<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Recipients,
    amount: Amount,
) -> Result<Outcome<L>, Full> {
    Ok(split_excess(run, from, to, amount)?.0)
}

/// [`KeywordEffect::ExcessToController`](vellum_card::KeywordEffect::ExcessToController): the same
/// damage from the ability's source, whose outcome says whether any of it was excess. That is
/// settled as the damage event is modified (see [CR 120.4a]), before prevention or replacement
/// changes what is dealt, so damage that is all prevented can still have had excess.
///
/// [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
#[cold]
#[inline(never)]
pub(crate) fn excess_reported<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
    amount: Amount,
) -> Result<Outcome<L>, Full> {
    let (dealt, did) = split_excess(run, Objects::This, Recipients::Permanents(to), amount)?;
    Ok(Outcome { did, ..dealt })
}

/// Deals the damage that [`excess_to_controller`] describes, and says whether any was excess.
fn split_excess<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Recipients,
    amount: Amount,
) -> Result<(Outcome<L>, bool), Full> {
    let source = if from == Objects::This {
        run.resolution().needed_source()
    } else {
        let mut sources = run.permanents(from);
        run.state().next_permanent(&mut sources).map(Into::into)
    };
    let Some(source) = source else {
        return Ok((Outcome::NOTHING, false));
    };
    let mut any_excess = false;
    let lost = run.sum_life_lost();
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let mut hits = Hits::<L>::default();
    let (_, objects) = parts(run, to)?;
    if let Some(objects) = objects {
        let amount = run.scene().amount(amount)?;
        let mut left = run.permanents(objects);
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            let target = Recipient::Permanent(permanent.into());
            let game = run.game();
            let lethal = excess::lethal(game.state, game.table, source, target);
            let slot = permanent.slot();
            let controller = game.state.controller(slot);
            let most = lethal.map_or(u64::MAX, |lethal| lethal.amount);
            let dealt = amount.to_u64().min(most);
            let count = |n| L::Count::try_from_u64(n).ok_or_else(Full::here);
            if dealt > 0 {
                add::<L>(&mut hits, target, count(dealt)?)?;
            }
            let rest = amount.to_u64() - dealt;
            if rest > 0 {
                any_excess = true;
                add::<L>(&mut hits, Recipient::Player(controller), count(rest)?)?;
            }
        }
    }
    let dealt = deal(run, source, &hits, Bitboard::EMPTY, Preventable::Yes)?;
    run.match_life_lost(lost)?;
    Ok((dealt, any_excess))
}

/// Each recipient once, with all the damage it is dealt.
type Hits<L> = <L as Layout>::Queue<Option<(Recipient<L>, <L as Layout>::Count)>, MOST>;

/// Adds `amount` to what `to` is dealt.
fn add<L: Layout>(hits: &mut Hits<L>, to: Recipient<L>, amount: L::Count) -> Result<(), Full> {
    let named = (hits.as_mut_slice().iter_mut().flatten()).find(|(recipient, _)| *recipient == to);
    if let Some((_, dealt)) = named {
        let sum = dealt.to_u64().checked_add(amount.to_u64());
        *dealt = sum.and_then(L::Count::try_from_u64).ok_or(Full::here())?;
        return Ok(());
    }
    hits.push(Some((to, amount)))
}
