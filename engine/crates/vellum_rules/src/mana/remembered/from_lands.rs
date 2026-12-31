//! A card that an effect has a player play with mana abilities of lands alone, every mana of which
//! is spent on it ([`vellum_card::CastTerms::mana_only_from_lands`]).
//!
//! The rule change [`vellum_card::MANA_ONLY_FROM_LANDS`] is in force for the player while they play
//! the card. It bans the mana abilities of their other permanents as any such rule change does, and
//! this module reads the rest of the sentence from it: every mana a land produces for the payment
//! is spent on it ([`Paying::spends_all_made`]). Mana that another effect adds as the land is
//! tapped, such as Wild Growth's, is not produced by the land (see CR 106.3), so it may stay in
//! the pool. A plan spends the rest itself ([`spends_all`]). A step before a plan, such as
//! activating Phyrexian Tower, spends what it made at once (`casting::outlets`).
//!
//! Implements: none. The module above declares the rules of paying with mana.

use vellum_card::MANA_ONLY_FROM_LANDS;
use vellum_kernel::UnsignedNumber as _;

use super::Paying;
use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::mana::KINDS;
use crate::mana::rich::added;
use crate::mana::solver::PlanRef;
use crate::mana::sources::Sources;
use crate::replacement::event::Sink;
use crate::state::{Affects, Payload, State};
use crate::table::{Capability, GameTable};

/// Whether `player` is playing a card that way now.
#[inline]
pub(crate) fn plays_from_lands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    t.can(Capability::MarksMana) && bound(s, t) == Some(player)
}

/// Whether any player is. No other player casts a spell meanwhile (see CR 608.2g).
#[inline]
pub(crate) fn is_under_way<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    t.can(Capability::MarksMana) && bound(s, t).is_some()
}

/// The player that the rule change is in force for. Only the effect that has them play the card
/// starts it, so the effects say so without the layer results, which a payment may have made stale.
#[cold]
#[inline(never)]
fn bound<L: Layout>(s: &State<L>, t: &GameTable) -> Option<Seat> {
    let rule = t.rule_id(&MANA_ONLY_FROM_LANDS)?;
    s.effects().iter().find_map(|e| {
        if let Affects::Player(player) = e.affected
            && e.payload == Payload::Rule(rule)
        {
            Some(player)
        } else {
            None
        }
    })
}

impl<L: Layout> Paying<L> {
    /// Whether every mana that a mana ability makes for it has to be spent on it.
    #[inline]
    pub(crate) fn spends_all_made(&self) -> bool {
        self.spends_all_made
    }
}

/// Whether `plan`, which pays a cost of `total` mana with `pool` floating before it, spends all the
/// mana its sources produce: no more of any kind floats after it than other effects added
/// ([`added`]), and what it had and made is what it spends and leaves in the pool. The rest would be restricted mana left over, which floats apart from the
/// pool's counts (see CR 106.6).
pub(in crate::mana) fn spends_all<L: Layout>(
    sources: &Sources<L>,
    plan: PlanRef<'_, L>,
    pool: &[L::Mana; KINDS],
    total: u64,
) -> bool {
    let sum = |mana: &[L::Mana; KINDS]| mana.iter().map(|n| n.to_u64()).sum::<u64>();
    let p = plan.plan;
    let mut made = u64::from(p.remembered.count_ones());
    for (i, class) in sources.classes().iter().enumerate() {
        made += u64::from(p.taps[i]) * u64::from(class.amount);
    }
    let mut spent = total;
    let mut others = [0; KINDS];
    if let Some(sequence) = plan.sequence {
        for step in &sequence.steps {
            let act = &sources.extras[usize::from(step.extra)].activations[step.activation];
            for (k, n) in others.iter_mut().enumerate() {
                *n += added(act, k).min(step.made[k].to_u64());
            }
        }
        let (from_steps, on_prices) = sequence.made_and_priced();
        made += from_steps;
        spent += on_prices;
    }
    (p.left.iter().zip(pool).zip(others))
        .all(|((left, before), others)| left.to_u64() <= before.to_u64() + others)
        && sum(pool) + made == spent + sum(&p.left)
}

/// The largest X beyond the least one, tried one by one, that a spell cast that way may have.
/// Leaving no mana over allows some values and not one between them: Ancient Tomb and a Mountain pay
/// {X}{R} for 0 and for 2.
pub(crate) const X_TRIED: u64 = 63;

/// Permanents and, by kind, mana that other effects add to each.
pub(crate) type Added<L> = Vec<(<L as Layout>::Slot, [u64; KINDS])>;

/// By kind, the most mana that other effects add as each of `player`'s untapped permanents they
/// add to is tapped.
pub(crate) fn added_by_others<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
) -> Result<Added<L>, Full> {
    let mut out = Vec::new();
    for extra in Sources::of(s, t, player, Bitboard::EMPTY, paying)?.extras {
        let most = std::array::from_fn(|k| {
            (extra.activations.iter())
                .map(|act| added(act, k))
                .max()
                .unwrap_or(0)
        });
        if most != [0; KINDS] {
            out.extend(
                extra
                    .members
                    .one_per_stack()
                    .sorted(|slot| slot)
                    .into_iter()
                    .map(|m| (m, most)),
            );
        }
    }
    Ok(out)
}

/// Whether `player` can pay `cost` for `paying`, which spends all the mana it makes.
#[cold]
#[inline(never)]
pub(in crate::mana) fn pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl vellum_card::mana::SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    let plans = crate::mana::plans(s, t, &mut Sink::off(), player, cost, exclude, true, paying)?;
    if !plans.is_empty() {
        return Ok(true);
    }
    let generic = L::Mana::try_from_u64(cost.generic.to_u64()).ok_or(Full::here())?;
    let cost = (cost.map_generic(|_| generic))
        .try_map_symbols()
        .ok_or(Full::here())?;
    crate::casting::outlets::payable_by_steps(s, t, player, cost, exclude, paying)
}
