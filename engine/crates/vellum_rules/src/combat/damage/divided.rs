//! Damage divided among targets, each dealt the share announced for it.
//!
//! Implements: none. The combat damage module declares the rules of dealing damage.

use vellum_kernel::Number as _;

use super::{OneGain, excess, note_hit, note_player};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::Preventable;
use crate::replacement::event::Recipient;
use crate::state::Target;

/// Deals the announced shares. The share at an illegal target's place is lost (see [CR 608.2b]):
/// "Illegal targets, if any, won't be affected by parts of a resolving spell's effect for which
/// they're illegal." See [CR 601.2d]: "Each of these targets must receive at least one of whatever
/// is being divided." A forced share is one point if several recipients remain, else the remainder.
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
/// [CR 601.2d]: https://yawgatog.com/resources/magic-rules/#R6012d
#[cold]
#[inline(never)]
pub(super) fn divided<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spec: vellum_card::SpecIx,
    total: vellum_card::DividedTotal,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let mut remaining = match total {
        vellum_card::DividedTotal::Fixed(n) => L::Count::from(n),
        vellum_card::DividedTotal::X => run.resolution().entry.x,
        vellum_card::DividedTotal::Of(_)
        | vellum_card::DividedTotal::UpTo(_)
        | vellum_card::DividedTotal::Carried => {
            let resolution = run.resolution();
            crate::casting::announced_total(&resolution.entry, &resolution.damage_shares, spec)
        }
    };
    let allocated = {
        let resolution = run.resolution();
        let legal = &run.scene().registers.legal;
        let mut allocated: L::Queue<_, { crate::state::TARGETS }> = Default::default();
        let mut targets = crate::state::placed(resolution.entry.targets.as_slice())
            .filter(|&(_, target)| target.spec() == spec)
            .peekable();
        while let Some((place, target)) = targets.next() {
            let announced = resolution.damage_shares.get(place);
            let share = if targets.peek().is_none() {
                remaining
            } else {
                announced.max(L::Count::ONE)
            };
            remaining -= share;
            if legal.contains(place) {
                allocated.push_bounded((target, share));
            }
        }
        allocated
    };
    let mut damaged = Bitboard::EMPTY;
    let mut gain = OneGain::new(run.game());
    let mut excess = excess::Excess::new(run.game().table);
    let mut to_players = PlayerSet::NOBODY;
    let recipient = |target: Target<L>| {
        if let Some(player) = target.as_player() {
            Recipient::Player(player)
        } else {
            Recipient::Permanent(target.as_object().expect("a permanent target"))
        }
    };
    let mut each =
        (allocated.as_slice().iter()).map(|&(target, share)| (source, recipient(target), share, 1));
    gain.share_limited(run.game(), Preventable::Yes, &mut each)?;
    for &(target, share) in allocated.as_slice() {
        let to = recipient(target);
        let game = run.game();
        let lethal = gain.lethal(&excess, game, source, to);
        let (damage, to) = gain.deal(game, source, to, share)?;
        note_player::<L>(&mut to_players, damage, to);
        excess.note(lethal, damage, to)?;
        note_hit::<L>(&mut damaged, damage, to);
    }
    gain.note_parted(&mut damaged, &mut to_players);
    let dealt = gain.dealt();
    gain.gain(run.game(), &mut excess)?;
    excess.keep(run);
    run.dealt_to_players(to_players);
    Ok(Outcome::of_count(damaged, dealt))
}
