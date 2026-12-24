//! One source dealing different amounts of damage to several recipients at the same time.
//!
//! Implements: none. The damage module declares the rules of damage from an effect.

use vellum_card::{Amount, Objects, Recipients};
use vellum_kernel::UnsignedNumber as _;

use super::{Bitboard, OneGain, Outcome, Recipient, Run, excess, parts};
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
/// once, when the effect is applied." A recipient that is an illegal target is dealt nothing,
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
    let mut hits = L::Queue::<Option<(Recipient<L>, L::Count)>, MOST>::default();
    let mut damaged = Bitboard::EMPTY;
    for &(to, amount) in amounts {
        let amount = run.scene().amount(amount)?;
        let (players, objects) = parts(run, to)?;
        if let Some(players) = players {
            for player in run.state().players_in_turn_order(players) {
                hits.push(Some((Recipient::Player(player), amount)))?;
            }
        }
        if let Some(objects) = objects {
            let mut left = run.permanents(objects);
            damaged |= left.slots();
            while let Some(permanent) = run.state().next_permanent(&mut left) {
                hits.push(Some((Recipient::Permanent(permanent.into()), amount)))?;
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
        let damage = u32::try_from(damage.to_u64()).map_err(|_| Full::here())?;
        to_players |= damage > 0 && matches!(to, Recipient::Player(_));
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
