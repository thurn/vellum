//! One source dealing different amounts of damage to several recipients at the same time.
//!
//! Implements: none. The damage module declares the rules of damage from an effect.

use vellum_card::{Amount, Objects, Recipients};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Bitboard, OneGain, Outcome, Recipient, Run, excess, note_hit, parts};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};

/// The scratch list of [`instruction`] holds this many recipients in `Small` and grows in
/// `Large`.
const MOST: usize = 8;

/// [`Effect::DealDamageSplit`](vellum_card::Effect::DealDamageSplit): "This deals 5 damage to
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
    let mut damaged = Bitboard::EMPTY;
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
    let (mut dealt, mut to_players) = (0_u32, false);
    let mut gain = OneGain::new(run.game());
    let mut excess = excess::Excess::new(run.game().table);
    for &(to, amount) in hits.as_slice().iter().flatten() {
        let game = run.game();
        let lethal = gain.lethal(&excess, game, source, to);
        let (damage, dealt_to) = gain.deal(game, source, to, amount)?;
        excess.note(lethal, damage, dealt_to)?;
        note_hit::<L>(&mut damaged, damage, dealt_to);
        let damage = u32::try_from(damage.to_u64()).map_err(|_| Full::here())?;
        to_players |= damage > 0 && matches!(dealt_to, Recipient::Player(_));
        dealt = dealt.checked_add(damage).ok_or(Full::here())?;
    }
    gain.gain(run.game(), &mut excess)?;
    excess.keep(run);
    run.dealt_to_player(to_players);
    Ok(Outcome {
        did: to_players,
        ..Outcome::of(damaged, dealt)?
    })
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
