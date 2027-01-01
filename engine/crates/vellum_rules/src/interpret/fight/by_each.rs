//! [`vellum_card::DamageInstruction::DealDamageByEach`]: each source deals damage to its own controller or to
//! the permanent it's attached to.
//!
//! Implements: none. The enclosing module declares the rules.

use vellum_card::{Objects, OwnRecipient};
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::{
    begin_at_once, deal_gathered, deal_total, dealt_by_stack, gathered, offer_at_once,
    share_limited, with_dealt,
};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::combat::damage;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::Preventable;
use crate::replacement::damage::limited::Dealing;
use crate::replacement::event::{Dealers, Recipient};
use crate::stack::trigger::damage::SourceTotal;
use crate::state::ObjectRef;

/// "Each enchantment deals 2 damage to its controller." Every permanent `from` names is the
/// source of `amount` damage to its own recipient (see [CR 120.2b]): "The spell or ability will
/// specify which object deals that damage." Who is dealt damage is read before any is dealt, and
/// all of it is dealt at the same time.
///
/// [CR 120.2b]: https://yawgatog.com/resources/magic-rules/#R1202b
#[cold]
#[inline(never)]
pub(super) fn deal<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: OwnRecipient,
    amount: u8,
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    damage::keep_counters(game.state, game.sink);
    let done = deal_each(run, from, to, amount);
    damage::put_kept_counters(run.game(), done)
}

/// [`deal`], but for the counters that infect and wither put, which it keeps.
fn deal_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: OwnRecipient,
    amount: u8,
) -> Result<Outcome<L>, Full> {
    let mut hits: Vec<(ObjectRef<L>, Recipient<L>)> = Vec::new();
    let mut sources = run.permanents(from);
    while let Some(source) = run.state().next_permanent(&mut sources) {
        let s = run.state();
        let recipient = match to {
            OwnRecipient::Controller => Recipient::Player(s.controller(source.slot())),
            OwnRecipient::Host => {
                let host = s.object(source.slot()).attached_to();
                let Some(host) = host.and_then(|host| s.permanent_at(host)) else {
                    continue;
                };
                Recipient::Permanent(host.into())
            }
        };
        hits.push((source.into(), recipient));
    }
    let n = L::Count::from(amount);
    let mut total = L::Count::default();
    let mut damaged = Bitboard::EMPTY;
    let mut to_players = PlayerSet::NOBODY;
    // The permanents that have lost a shield counter to this damage.
    let mut shielded = Bitboard::EMPTY;
    let mut prevented = crate::replacement::Prevented::while_replacing(run.game());
    let mut at_once = begin_at_once(run, hits.len());
    let mut gathered = gathered(run);
    let mut totals = Vec::new();
    for &(source, intended) in &hits {
        let tokens = damage::tokens_of(run.state(), source);
        if let Some(gathered) = &mut gathered {
            gathered.expects(source, intended, n, tokens);
        }
    }
    if run.state().has_damage_effects() {
        let each: Vec<Dealing<L>> = (hits.iter())
            .map(|&(source, to)| (source, to, n, damage::tokens_of(run.state(), source)))
            .collect();
        share_limited(run, &mut gathered, &mut prevented, &each)?;
    }
    for &(source, intended) in &hits {
        let game = run.game();
        let tokens = damage::tokens_of(game.state, source);
        let (dealt, to) = if let Some(gathered) = &mut gathered {
            // Gathered damage is noted as it is dealt instead ([`Gathered::deal_of_several`]).
            let (dealt, to) = gathered.add(game, source, intended, n, tokens, Preventable::Yes)?;
            let mut of_source = SourceTotal::new(source);
            gathered.note_total(&mut of_source, to, dealt)?;
            totals.push(of_source);
            (dealt, to)
        } else {
            at_once.before(game.state, game.table, source, intended);
            let before = matches!(intended, Recipient::Permanent(p) if shielded.contains(p.slot));
            let together = prevented.as_mut();
            let ((dealt, to, shield), dealers) = if L::Multiplicity::SUPPORTED && tokens > 1 {
                dealt_by_stack(game, source, intended, n, tokens, before, together)?
            } else {
                let dealt = damage::dealt(game, source, intended, n, false, before, together)?;
                (dealt, Dealers::ONE)
            };
            if let Recipient::Permanent(permanent) = intended
                && shield
                && to == intended
            {
                shielded.insert(permanent.slot);
            }
            let game = run.game();
            at_once.add(game.state, game.table, source, to, dealt)?;
            deal_total(run, source, dealers, (to, dealt))?;
            (dealt, to)
        };
        damage::note_player::<L>(&mut to_players, dealt, to);
        total = with_dealt(run.state(), total, (to, dealt))?;
        if let Recipient::Permanent(permanent) = to
            && !dealt.is_zero()
        {
            damaged.insert(permanent.slot);
        }
    }
    if let Some(mut gathered) = gathered {
        gathered.note_parted(&mut damaged, &mut to_players);
        deal_gathered(run, &mut gathered, totals, &mut at_once)?;
    }
    if let Some(prevented) = prevented {
        prevented.put(run.game())?;
    }
    offer_at_once(run, at_once)?;
    run.dealt_to_players(to_players);
    Ok(Outcome::of_count(damaged, total))
}
