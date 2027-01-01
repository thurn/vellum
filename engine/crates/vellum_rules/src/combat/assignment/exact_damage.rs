//! Exact combat damage assignments for combats with banding, or with a creature whose damage is
//! divided freely ([`freely`]) or by another player than its controller ([`by_defender`]).

mod trample;

use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{
    Assignment, assigned, assigner, assigns_now, attacked, by_defender, freely, over_planeswalkers,
};
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose};
use crate::combat::damage::ASKED_APART;
use crate::decision::{Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Recipient, Sink};
use crate::state::{
    AttackTarget, CombatRole, DamageDivision, DamageShare, LethalAssignment, Pending, State,
};
use crate::table::{Capability, GameTable};
use crate::zones::tokens::stack::apart;

/// Begins with an empty assignment. No damage is dealt while any chooser is still assigning.
///
/// Under [CR 510.1], "First, the active player announces how each attacking creature assigns its
/// combat damage, then the defending player announces how each blocking creature assigns its
/// combat damage."
///
/// [CR 510.1]: https://yawgatog.com/resources/magic-rules/#R5101
#[cold]
#[inline(never)]
///
/// An attacker that a pick of `picks` names assigns all its damage without a division: to what it
/// attacks, as though it weren't blocked ([`super::amount::ask`]), or to a creature
/// ([`super::onto_creature::ask`]). The damage of one in `divided` is divided among the
/// defending player and creatures they control ([`freely::ask`]).
pub(super) fn begin<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    picks: &[LethalAssignment<L>],
    divided: Bitboard<L::Slot>,
) -> Result<(), Full> {
    split_recipients(s, t, sink, divided)?;
    let mut shares: L::Queue<DamageShare<L>, 32> = Default::default();
    for &source in s.battlefield() {
        if divided.contains(source) {
            shares.push(freely::mark(source))?;
        }
        let Some(pick) = picks.iter().find(|pick| pick.source == source) else {
            continue;
        };
        shares.push(DamageShare {
            source,
            // Itself, as [`DamageShare::target`] says, or the creature chosen.
            target: Some(pick.target),
            amount: assigned(s, t, source),
        })?;
    }
    advance(s, t, sink, super::amount::chosen(picks), shares)
}

/// Splits the stacks of tokens that a player may give damage as they like, so that each token can be
/// given damage of its own: lethal damage is each token's (see CR 510.1c), and what a stack takes as
/// a whole is lost past the tokens it kills (`damage::on_stack`). These are the recipients of a
/// source in `divided`, and of one whose damage is assigned by a player who is not its controller,
/// who protects the tokens and may give one of them all of it. No more tokens are split off than
/// there is damage, nor more than a player is asked about one at a time.
fn split_recipients<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    divided: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if !L::Multiplicity::SUPPORTED || !s.has_stacks() {
        return Ok(());
    }
    // A token split off comes after these.
    let before = s.battlefield().len();
    for place in 0..before {
        let source = s.battlefield()[place];
        let at_will = divided.contains(source);
        if !assigns_now(s, source) || !at_will && assigner(s, t, source) == s.controller(source) {
            continue;
        }
        let damage = assigned(s, t, source).to_u64();
        let recipients = if at_will {
            freely::recipients(s, source)
        } else {
            super::recipients(s, source)
        };
        for place in 0..before {
            let slot = s.battlefield()[place];
            if !recipients.contains(slot) {
                continue;
            }
            let most = damage.min(ASKED_APART).saturating_sub(1);
            apart(s, sink, Bitboard::single(slot), most)?;
        }
    }
    Ok(())
}

/// The next creature to assign its damage. One whose damage is divided freely goes first, and so does
/// an attacker whose damage another player assigns, since a trampler can count what its blockers have
/// been assigned but not what they might be.
fn next_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    done: Bitboard<L::Slot>,
    shares: &[DamageShare<L>],
) -> Option<L::Slot> {
    s.battlefield()
        .iter()
        .copied()
        .filter(|&slot| {
            !done.contains(slot) && assigns_now(s, slot) && !assigned(s, t, slot).is_zero()
        })
        .min_by_key(|&slot| match s.object(slot).combat() {
            CombatRole::Attacking { .. } if freely::divides(shares, slot) => 0,
            CombatRole::Attacking { .. } if by_defender::assigner(s, t, slot).is_some() => 0,
            CombatRole::Attacking { .. } if !over_planeswalkers::tramples(s, t, slot) => 0,
            CombatRole::Attacking { .. } => 1,
            CombatRole::Blocking { .. } | CombatRole::None => 2,
        })
}

/// Completes forced assignments, stopping at the first creature with a choice. The
/// attacking creatures without trample assign before tramplers, so a trampler in
/// a band can count damage its companions have assigned to its blockers.
pub(super) fn advance<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut done: Bitboard<L::Slot>,
    mut shares: L::Queue<DamageShare<L>, 32>,
) -> Result<(), Full> {
    while let Some(source) = next_source(s, t, done, shares.as_slice()) {
        let recipients = freely::among(s, shares.as_slice(), source);
        let freely = freely::divides(shares.as_slice(), source);
        let amount = assigned(s, t, source);
        let mut dividing = DamageDivision {
            source,
            done,
            recipients,
            remaining: amount,
            shares,
        };
        if recipients.is_empty() {
            // CR 702.19d: "If an attacking creature with trample ... is blocked, but there
            // are no creatures blocking it when damage is assigned, its damage is assigned
            // to the defending player and/or planeswalker as though all blocking creatures
            // have been assigned lethal damage."
            if let CombatRole::Attacking { blocked, .. } = s.object(source).combat()
                && (freely || !blocked || over_planeswalkers::tramples(s, t, source))
            {
                give(&mut dividing, None, amount)?;
            }
        } else if let Some(last) = recipients.one_per_stack().sole()
            && !trample::allows(s, t, &dividing, last, amount - L::Count::ONE)
        {
            give(&mut dividing, Some(last), amount)?;
        } else {
            if !super::in_one_run::divides(s, sink) {
                s.ask(Pending::ExactCombatDamage(dividing));
                return Ok(());
            }
            while !dividing.remaining.is_zero() {
                s.ask(Pending::ExactCombatDamage(dividing.clone()));
                let question = decision(s, t, &dividing)?;
                let answer = crate::replacement::answer(s, sink, &question)?;
                let option = question.candidates.option(answer);
                share(s, &mut dividing, option.expect("an amount"))?;
                s.settle_question();
            }
        }
        shares = dividing.shares;
        done.insert(source);
    }
    s.settle_question();
    deal(s, t, sink, shares.as_slice())
}

/// Offers a share for the first remaining recipient. Zero is a legal share. When the
/// last creature can take less than the remainder, the rest goes to the attacked object
/// or player.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    dividing: &DamageDivision<L>,
) -> Result<Decision<L>, Full> {
    let first = first_recipient(s, dividing);
    let mut options: L::Queue<_, { crate::decision::OPTIONS }> = Default::default();
    for amount in 0..=dividing.remaining.to_i64() {
        let amount = L::Count::try_from_i64(amount).expect("within the remaining count");
        if trample::allows(s, t, dividing, first, amount) {
            options.push(Opt::Number(amount))?;
        }
    }
    let player = assigner(s, t, dividing.source);
    Ok(Decision::options(
        player,
        DecisionKind::DamageDivision,
        options,
        Prompt::new(Purpose::CombatDamage).part(Part::Count),
    )
    .about(Bitboard::single(first)))
}

fn first_recipient<L: Layout>(s: &State<L>, dividing: &DamageDivision<L>) -> L::Slot {
    s.battlefield()
        .iter()
        .copied()
        .find(|&slot| dividing.recipients.contains(slot))
        .expect("a damage recipient")
}

fn give<L: Layout>(
    dividing: &mut DamageDivision<L>,
    target: Option<L::Slot>,
    amount: L::Count,
) -> Result<(), Full> {
    if !amount.is_zero() {
        dividing.shares.push(DamageShare {
            source: dividing.source,
            target,
            amount,
        })?;
        dividing.remaining -= amount;
    }
    Ok(())
}

/// Gives the first remaining recipient the amount `opt`, and what it attacks the rest after the last.
fn share<L: Layout>(
    s: &State<L>,
    dividing: &mut DamageDivision<L>,
    opt: Opt<L>,
) -> Result<(), Full> {
    let Opt::Number(amount) = opt else {
        unreachable!("exact damage offers an amount");
    };
    let first = first_recipient(s, dividing);
    give(dividing, Some(first), amount)?;
    dividing.recipients.remove(first);
    if dividing.recipients.is_empty() {
        let remainder = dividing.remaining;
        give(dividing, None, remainder)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
pub(super) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut dividing: DamageDivision<L>,
    opt: Opt<L>,
) -> Result<(), Full> {
    share(s, &mut dividing, opt)?;
    if !dividing.remaining.is_zero() {
        s.ask(Pending::ExactCombatDamage(dividing));
        return Ok(());
    }
    dividing.done.insert(dividing.source);
    advance(s, t, sink, dividing.done, dividing.shares)
}

/// Deals the shares (see CR 510.2), each share with no creature, or naming its own source,
/// going to what its source attacks.
fn deal<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    shares: &[DamageShare<L>],
) -> Result<(), Full> {
    let mut assigned: L::Queue<Assignment<L>, 32> = Default::default();
    for share in shares {
        if freely::is_mark(share) {
            continue;
        }
        let to = match share.target {
            Some(slot) if slot != share.source => Some(Recipient::Permanent(s.object_ref(slot))),
            None if freely::divides(shares, share.source) => (s.defending_player(share.source))
                .and_then(|player| attacked(s, AttackTarget::Player(player))),
            Some(_) | None => over_planeswalkers::past_blockers(s, t, share.source),
        };
        // One assignment for each share, and the shares' queue holds 32.
        let source_mult = if L::Multiplicity::SUPPORTED {
            L::Multiplicity::of(s.multiplicity(share.source)).expect("non-zero stack multiplicity")
        } else {
            L::Multiplicity::ONE
        };
        assigned.push_bounded(Assignment {
            source: s.object_ref(share.source),
            to,
            amount: share.amount,
            source_mult,
        });
    }
    if t.can(Capability::TrampleOverPlaneswalkers) {
        over_planeswalkers::spill(s, t, &mut assigned)?;
    }
    super::deal(s, t, sink, assigned.as_slice())
}
