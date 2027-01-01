//! Each of several sources deals damage to each of several recipients, players among them
//! ([`vellum_card::DamageInstruction::DealDamageFrom`]).
//!
//! Implements: none. The enclosing module declares the rules.

use vellum_card::{Objects, Recipients};
use vellum_kernel::Number as _;
use vellum_kernel::reference::Permanents;

use super::{begin_at_once, count, deal_gathered, offer_at_once, sources_of};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::combat::damage::excess::Excess;
use crate::combat::damage::{self, OneGain};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Recipient;
use crate::state::ObjectRef;
use crate::table::Capability;

/// Notes the damage that each of `sources` will deal to each of
/// `damaged` at the same time ([`OneGain::expects`]). One source needs no note, since nothing else
/// deals damage to the same permanent.
fn expect_all<L: Layout>(
    run: &Run<'_, '_, L>,
    gain: &mut OneGain<L>,
    sources: &[(ObjectRef<L>, L::Count, u64)],
    damaged: Permanents<L>,
) {
    if sources.len() < 2 {
        return;
    }
    let s = run.state();
    for &(source, n, tokens) in sources {
        let mut damaged = damaged;
        while let Some(permanent) = s.next_permanent(&mut damaged) {
            let to = Recipient::Permanent(permanent.into());
            gain.expects(source, to, n, tokens);
        }
    }
}

/// Resolves the players and permanents `to` names for [`deal_from_to_any`], returning `None` when
/// an attacked target is a battle or has left combat.
#[allow(clippy::type_complexity)]
fn from_recipients<L: Layout>(
    run: &Run<'_, '_, L>,
    to: Recipients,
) -> Option<(
    Option<vellum_card::Players>,
    Option<crate::ids::Seat>,
    Option<Objects>,
    Option<Bitboard<L::Slot>>,
)> {
    Some(match to {
        Recipients::Players(players) => (Some(players), None, None, None),
        Recipients::Permanents(objects) => (None, None, Some(objects), None),
        Recipients::Both(players, objects) => (Some(players), None, Some(objects), None),
        Recipients::AttackedBy(attacker) => match run.scene().attacked_by(attacker) {
            Some(crate::state::AttackTarget::Player(player)) => (None, Some(player), None, None),
            Some(crate::state::AttackTarget::Planeswalker(walker)) => {
                (None, None, None, Some(Bitboard::single(walker)))
            }
            Some(
                crate::state::AttackTarget::Battle(_)
                | crate::state::AttackTarget::Removed
                | crate::state::AttackTarget::RemovedPlaneswalker(_),
            )
            | None => return None,
        },
        Recipients::PlayersWho(..)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => {
            unreachable!("the definition check refuses these recipients here")
        }
    })
}

/// The object, its damage and how many tokens of its stack it stands for, of each source.
type Sources<L> = <L as Layout>::Queue<(ObjectRef<L>, <L as Layout>::Count, u64), 8>;

/// The sources that `from` names and what each deals to each recipient.
fn sources<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    amount: vellum_card::Amount,
) -> Result<Sources<L>, Full> {
    // How many tokens of its stack each source stands for is read here, because damage dealt to a
    // stack may split tokens from it, which deal their damage as part of the stack.
    let mut sources = Sources::<L>::default();
    let mut present = run.permanents(from);
    while let Some(source) = run.state().next_permanent(&mut present) {
        let n = if amount == vellum_card::Amount::Power(from) {
            count::<L>(run.state().derived(source.slot()).power.to_i64().max(0))?
        } else {
            run.scene().amount(amount)?
        };
        let source = source.into();
        let tokens = sources_of(run.state(), from, source);
        sources.push((source, n, tokens))?;
    }
    if sources.as_slice().is_empty()
        && let Some(source) = run.scene().source_elsewhere(from)
    {
        let tokens = sources_of(run.state(), from, source);
        sources.push((source, run.scene().amount(amount)?, tokens))?;
    }
    Ok(sources)
}

/// [`deal_from`](super::deal_from) to players, or to players and permanents. Each source's damage is dealt to all
/// of them and gains its controller life once for its lifelink (see [CR 702.15b]). A source
/// that has left the battlefield, as the enchanted creature lethal damage was dealt to has,
/// still deals its damage as it last existed, and so does a spell still on the stack as it is (see
/// [CR 608.2h]): "the effect uses the object's
/// last known information."
///
/// [CR 702.15b]: https://yawgatog.com/resources/magic-rules/#R70215b
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn deal_from_to_any<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Recipients,
    amount: vellum_card::Amount,
) -> Result<Outcome<L>, Full> {
    let Some((players, only_player, permanents, among)) = from_recipients(run, to) else {
        return Ok(Outcome::NOTHING);
    };
    let sources = sources(run, from, amount)?;
    let mut total = L::Count::default();
    let mut damaged = Bitboard::EMPTY;
    let mut to_players = PlayerSet::NOBODY;
    // The damage of all the sources is dealt at the same time, so what abilities count of the
    // damage they prevent is one total.
    let mut prevented = None;
    let mut gathered = None;
    let mut totals = Vec::new();
    let mut at_once = begin_at_once(run, sources.as_slice().len());
    // Gathered damage is noted as it is dealt instead ([`Gathered::deal_of_several`]).
    let notes = !run.game().table.can(Capability::GatherDamage);
    let mut excess = Excess::new(run.game().table);
    for (at, &(source, n, tokens)) in sources.as_slice().iter().enumerate() {
        let mut gain = OneGain::new(run.game());
        gain.after(prevented.take());
        gain.gather_after(gathered.take());
        if at == 0 {
            let named = among.map(|found| run.state().permanents_in(found));
            let left = named.or_else(|| permanents.map(|objects| run.permanents(objects)));
            let mut to = players.map_or(PlayerSet::NOBODY, |who| run.scene().players(who));
            if let Some(player) = only_player {
                to.insert(player);
            }
            gain.share_among(run.game(), sources.as_slice(), (Some(to), left))?;
        }
        if let Some(player) = only_player {
            let (dealt, to) =
                gain.deal_from(run.game(), source, Recipient::Player(player), n, tokens)?;
            if notes {
                let game = run.game();
                at_once.add(game.state, game.table, source, to, dealt)?;
            }
            damage::note_player::<L>(&mut to_players, dealt, to);
        }
        if let Some(players) = players {
            for player in run.in_turn_order(players) {
                let (dealt, to) =
                    gain.deal_from(run.game(), source, Recipient::Player(player), n, tokens)?;
                if notes {
                    let game = run.game();
                    at_once.add(game.state, game.table, source, to, dealt)?;
                }
                // A permanent may have been dealt it instead (see CR 614.9).
                damage::note_player::<L>(&mut to_players, dealt, to);
            }
        }
        let left = (among.map(|found| run.state().permanents_in(found)))
            .or_else(|| permanents.map(|objects| run.permanents(objects)));
        if let Some(mut left) = left {
            damaged = left.slots();
            if at == 0 && gain.asks_to_take() {
                expect_all(run, &mut gain, sources.as_slice(), left);
            }
            while let Some(permanent) = run.state().next_permanent(&mut left) {
                let to = Recipient::Permanent(permanent.into());
                let game = run.game();
                if notes {
                    at_once.before(game.state, game.table, source, to);
                }
                let lethal = gain.lethal(&excess, game, source, to);
                let (dealt, to) = gain.deal_from(game, source, to, n, tokens)?;
                excess.note(lethal, dealt, to)?;
                damage::note_player::<L>(&mut to_players, dealt, to);
                if notes {
                    let game = run.game();
                    at_once.add(game.state, game.table, source, to, dealt)?;
                }
            }
        }
        total = total.checked_add(gain.dealt()).ok_or_else(Full::here)?;
        gain.note_parted(&mut damaged, &mut to_players);
        prevented = gain.take_prevented();
        gathered = gain.take_gathered(run.game().table);
        if gathered.is_some() {
            totals.extend(gain.take_total());
        }
        gain.gain_from(run.game(), &mut excess, tokens)?;
    }
    if let Some(mut gathered) = gathered {
        excess = deal_gathered(run, &mut gathered, totals, &mut at_once)?;
    }
    excess.keep(run);
    if let Some(prevented) = prevented {
        prevented.put(run.game())?;
    }
    offer_at_once(run, at_once)?;
    run.dealt_to_players(to_players);
    let dealt = Outcome::of_count(damaged, total);
    // "If a player is dealt damage this way" asks about the players, when there are any.
    let did = if players.is_some() || only_player.is_some() {
        !to_players.is_empty()
    } else {
        dealt.did
    };
    Ok(Outcome { did, ..dealt })
}
