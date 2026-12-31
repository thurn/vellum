//! Paying a cost with the payer's own resources: their counters, their life or their hand.
//!
//! Implements: CR 107.14

use vellum_kernel::Number as _;

use super::top;
use crate::card::CostPart;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana;
use crate::replacement::event::{Event, Sink};
use crate::state::{Count, CounterKind, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

/// Whether the player can cover the parts payable in this kind of counter.
/// Each part draws on the same supply (see CR 118.3: "A player can't pay a cost without
/// having the necessary resources to pay it fully."). A "Pay X" part counts as 0, since X may be
/// 0: `casting::x_options` stops X at what these parts leave.
#[cold]
#[inline(never)]
pub(crate) fn counter_parts_fit<'a, L: Layout, I: Iterator<Item = &'a CostPart>>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kind: CounterKind,
    parts: impl FnOnce() -> I,
) -> bool {
    let total = parts()
        .filter_map(|part| {
            if let CostPart::PayCounters(k, n) = *part
                && k == kind
            {
                Some(u32::from(n))
            } else {
                None
            }
        })
        .sum();
    counter_payment_fits(s, t, player, kind, total)
}

/// Whether the player has enough counters of a kind to pay the entire cost (see CR 118.3).
#[cold]
#[inline(never)]
pub(crate) fn counter_payment_fits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kind: CounterKind,
    count: u32,
) -> bool {
    count == 0
        || (t.can(Capability::PlayerCounters)
            && s.player_counters_of(player, kind).to_i64() >= i64::from(count))
}

/// Pays the cost from the payer's supply.
/// In [CR 107.14], "To pay {E}, a player removes one energy counter from themselves."
///
/// [CR 107.14]: https://yawgatog.com/resources/magic-rules/#R10714
#[cold]
#[inline(never)]
pub(crate) fn pay_player_counters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    kind: CounterKind,
    count: u8,
) -> Result<(), Full> {
    pay_player_counter_count(s, t, sink, player, kind, L::Count::from(count))
}

/// Pays `count` counters of `kind` from the payer's supply, as [`pay_player_counters`] does,
/// for a count the player chose that may be beyond a `u8` in `Large`, or takes them from a player
/// for an effect that removes them. Energy paid or lost is counted for
/// the turn where a card asks how much was ([`Count::EnergyPaidOrLost`]).
#[cold]
#[inline(never)]
pub(crate) fn pay_player_counter_count<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    kind: CounterKind,
    count: L::Count,
) -> Result<(), Full> {
    if !count.is_zero() {
        s.remove_player_counters(player, kind, count);
        crate::continuous::layers::refresh(s, t, sink)?;
        if kind == CounterKind::Energy {
            s.count_by(t, Count::EnergyPaidOrLost, player, count)?;
        }
        let count = s.player_counters_of(player, kind);
        if count.is_zero() && !s.delayed().is_empty() {
            crate::stack::delayed_triggers::expire_without_player_counter(s, t, player, kind);
        }
        sink.note(Event::PlayerCounters {
            player,
            kind,
            count,
            added: L::Count::ZERO,
        });
    }
    Ok(())
}

/// Pays a part that takes the payer's own resources: their counters, their life or their hand.
/// The player who pays is the one casting the spell or activating the ability.
pub(super) fn pay_with_player<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    part: &CostPart,
) -> Result<(), Full> {
    let player = top(s).controller();
    let life = match *part {
        CostPart::PayCounters(kind, n) => {
            return pay_player_counters(s, t, sink, player, kind, n);
        }
        // X was announced as the ability was activated, and is no more than its controller's
        // counters ([`crate::casting::x_options`]).
        CostPart::PayCountersX(kind) => {
            let count = top(s).x;
            return pay_player_counter_count(s, t, sink, player, kind, count);
        }
        CostPart::DiscardHand => return mana::discard_hand(s, t, sink, player),
        // Every card in it, and none of an empty hand (see CR 701.20a).
        CostPart::RevealHand => {
            let hand = s.only_cards(s.zone(ZoneKey::Of(player, Zone::Hand)));
            super::choose::reveal_chosen(s, sink, player, hand);
            return Ok(());
        }
        CostPart::Life(n) => L::Life::from(n),
        // X was announced as the ability was activated or the spell cast, and is no more than
        // its controller's life ([`crate::casting::x_options`]).
        // An amount of life was worked out as the ability was activated, and is kept alike.
        CostPart::LifeX | CostPart::LifeFor(_) => top(s).x.to_layout().ok_or(Full::here())?,
        CostPart::This(_)
        | CostPart::Chosen(..)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::PayCountersFor(..)
        | CostPart::GenericFor(_)
        | CostPart::ManaForEach(..)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::OneOf(_)
        | CostPart::GetPoison(_)
        | CostPart::StickerKicker
        | CostPart::Choose(_)
        | CostPart::OpponentGainsLife(_)
        | CostPart::EachOtherPlayerGainsLife(_)
        | CostPart::TargetOpponentDraws(_)
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. }
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::ExileTopOfGraveyard { .. }
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::RollDie(_)
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_) => unreachable!("a part its player pays with no object"),
    };
    // See CR 119.4: "If a player pays life, the payment is subtracted from their life total; in
    // other words, the player loses that much life".
    life::pay(&mut Game::new(s, t, sink), player, life)
}
