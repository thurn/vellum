//! The instructions carried out as a permanent enters ([`vellum_card::Rewrite::Also`]): turning
//! other permanents face down, milling, discarding a hand, sacrificing and giving an emblem.
//!
//! Implements: none. Carries out what its parent module finds.
//!
//! See [CR 614.1c]: "Effects that read ... “As [this permanent] enters . . . ” ... are
//! replacement effects."
//!
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c

use vellum_card::{Amount, Behavior, Effect, PaidAmount, ReplacementRoll};

use crate::actions::discard::caused_by;
use crate::actions::sacrifice::sacrifice_all;
use crate::card::Ability;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::objects::turn_down;
use crate::replacement::event::{EventKind, Reason, Sink};
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;
use crate::zones::move_all_by;
use vellum_kernel::{Number as _, UnsignedNumber as _};

/// The value of `amount`, a number, a multiple of it or a fixed number less it, where `counted` is that number for the
/// permanent entering, which does not remember it yet: how many times it was kicked, or its X.
/// A difference below zero is zero (see CR 107.1b).
pub(super) fn multiple<L: Layout>(amount: Amount, counted: L::Count) -> Result<L::Count, Full> {
    if let Amount::Difference(&Amount::Fixed(from), _) = amount {
        let left = u64::from(from).saturating_sub(counted.to_u64());
        return L::Count::try_from_u64(left).ok_or_else(Full::here);
    }
    let each = if let Amount::Times(each, _) = amount {
        each
    } else {
        1
    };
    let product = u64::from(each).saturating_mul(counted.to_u64());
    L::Count::try_from_u64(product).ok_or_else(Full::here)
}

/// How many +1/+1 counters the permanent in `slot`, whose X is `x`, enters with for the dice that
/// `controller` rolls ([`vellum_card::Rewrite::EnterWithRolledCounters`]).
#[cold]
#[inline(never)]
pub(super) fn rolled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    controller: Seat,
    (roll, x): (ReplacementRoll, L::Count),
) -> Result<L::Count, Full> {
    // The definition check lets through only a fixed number and X.
    let count = if let Amount::Fixed(n) = *roll.count {
        u64::from(n)
    } else {
        x.to_u64()
    };
    let source = Some(s.object_ref(slot));
    let game = &mut Game::new(s, t, sink);
    let total = crate::actions::dice::total(game, controller, source, (count, roll.sides))?;
    L::Count::try_from_u64(total.into()).ok_or_else(Full::here)
}

/// Carries out the body of `ability`, which the card table limits to these instructions, as the
/// permanent in `slot`, kicked `kicks` times, enters under `controller`.
#[cold]
#[inline(never)]
pub(super) fn also<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (slot, batch): (L::Slot, &[L::Slot]),
    controller: Seat,
    (ability, kicks): (&Ability, L::Count),
) -> Result<(), Full> {
    let Behavior::Data(effect) = ability.body() else {
        return Ok(());
    };
    // The interpreter, which records each instruction it runs, never sees these.
    if let Effect::TurnFaceDown(objects) = *effect {
        crate::coverage::hit(effect);
        turn_down::as_enters(s, t, sink, slot, controller, objects)?;
    } else if let Effect::Mill { count, .. } = *effect {
        crate::coverage::hit(effect);
        // A count of kicks is not yet the permanent's to remember.
        let n = if let Amount::Paid(PaidAmount::TimesKicked)
        | Amount::Times(_, &Amount::Paid(PaidAmount::TimesKicked)) = count
        {
            multiple::<L>(count, kicks)?
        } else {
            let n = crate::interpret::amount_for(s, t, slot, controller, count)?;
            super::others::count::<L>(n)?
        };
        crate::actions::mill::mill(&mut Game::new(s, t, sink), controller, n)?;
    } else if let Effect::Discard { .. } = *effect {
        crate::coverage::hit(effect);
        discard_hand(s, t, sink, (slot, batch), controller)?;
    } else if let Effect::Sacrifice(objects) = *effect {
        crate::coverage::hit(effect);
        // What is entering is not on the battlefield yet, so it stays.
        let named = crate::interpret::objects_for(s, t, slot, controller, objects);
        let permanents = s.permanents_in(named);
        let game = &mut Game::new(s, t, sink);
        caused_by(game, controller, |game| sacrifice_all(game, permanents))?;
    } else if let Effect::GetEmblem { emblem, .. } = *effect {
        crate::coverage::hit(effect);
        let card = t.index_of(emblem);
        let card = card.expect("an emblem missing from its card's tokens");
        // The emblem may speak of the permanent, which is a new object once it has entered.
        sink.emblems.push((slot, controller, card));
    }
    Ok(())
}

/// "As this enters, discard your hand": `player` discards every card in it at once, but for the
/// permanent entering in `slot` and whatever enters with it (`batch`), which are on their way to
/// the battlefield. An empty hand discards nothing. See [CR 701.9a].
///
/// [CR 701.9a]: https://yawgatog.com/resources/magic-rules/#R7019a
fn discard_hand<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (slot, batch): (L::Slot, &[L::Slot]),
    player: Seat,
) -> Result<(), Full> {
    let mut cards = s.zone(ZoneKey::Of(player, Zone::Hand));
    cards.remove(slot);
    for &other in batch {
        cards.remove(other);
    }
    if cards.is_empty() {
        return Ok(());
    }
    let game = &mut Game::new(s, t, sink);
    caused_by(game, player, |game| {
        move_all_by(game, player, cards, Zone::Graveyard, Reason::Discard)
    })?;
    if t.listens_anywhere().hears(EventKind::DiscardBatch) {
        crate::stack::trigger::discard_batch(s, t, player, Some(player), cards)?;
    }
    Ok(())
}

/// Gives the emblems of the permanents that have just entered ([`also`]), each linked to its
/// permanent where the emblem speaks of the cards exiled with it. One whose permanent did not enter
/// is not given.
#[cold]
#[inline(never)]
pub(in crate::replacement) fn give_emblems<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    for (giver, player, card) in std::mem::take(&mut sink.emblems) {
        if s.permanent_at(giver).is_none() {
            continue;
        }
        let giver = s.object_ref(giver);
        crate::zones::emblems::create_from(&mut Game::new(s, t, sink), player, card, giver)?;
    }
    Ok(())
}
