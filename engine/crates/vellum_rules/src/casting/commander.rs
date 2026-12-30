//! Casting a commander from the command zone, and the commander tax.
//!
//! Implements: CR 903.8
//!
//! By [CR 903.8], "A player may cast a commander they own from the command zone. A commander
//! cast from the command zone costs an additional {2} for each previous time the player casting
//! it has cast it from the command zone that game." The cast is a plain one from another zone,
//! like a cast under a permission from exile, and the tax is generic mana added where the
//! total cost is found (CR 601.2f). A commander may say to pay life instead of that mana, which
//! is then an additional cost of life. The cast is counted as it becomes cast (CR 601.2i), so a
//! cast that never finishes adds nothing.
//!
//! [CR 903.8]: https://yawgatog.com/resources/magic-rules/#R9038

use vellum_card::CommanderKeyword;

use super::steps::top;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The commanders `player` owns in the command zone, which they may cast from there. Out of
/// line: only a game with a card in the command zone comes here.
#[cold]
#[inline(never)]
pub(super) fn sources<L: Layout>(s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
    s.command_zone() & s.commanders_of(player)
}

/// Whether `player` may cast the card in `slot` from the command zone: a commander there
/// that they own.
#[inline]
pub(super) fn castable<L: Layout>(s: &State<L>, player: Seat, slot: L::Slot) -> bool {
    s.in_command_zone(slot) && s.is_commander(slot) && s.object(slot).owner() == Some(player)
}

/// The mana of the commander tax on the commander in `slot`: {2} for each time it has been cast
/// from the command zone before, and none where it is paid with life ([`life_tax`]).
#[inline]
pub(super) fn tax<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u64 {
    if life_tax(s, t, slot) > 0 {
        return 0;
    }
    2 * u64::from(s.casts(slot))
}

/// The life casting the commander in `slot` from the command zone takes in place of the mana of
/// its tax, where it says so ([`vellum_card::Ability::commander_tax_paid_in_life`]): an
/// additional cost, once for each previous cast (see CR 903.8, see CR 118.8).
#[inline]
pub(super) fn life_tax<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u8 {
    if !t.can(Capability::CommanderTaxInLife) || s.casts(slot) == 0 {
        return 0;
    }
    printed_life_tax(s, t, slot).saturating_mul(s.casts(slot))
}

/// The life the commander in `slot` pays for each previous cast, as its card says.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a card in the command zone is its printed card, whichever face is cast"
)]
fn printed_life_tax<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u8 {
    let Some(def) = s.card_def(t, slot) else {
        return 0;
    };
    (def.face_ixs())
        .flat_map(|face| def.face(face).abilities)
        .find_map(|ability| match ability.commander_keyword_of() {
            Some(CommanderKeyword::TaxPaidInLife(life)) => Some(life),
            _ => None,
        })
        .unwrap_or(0)
}

/// [`life_tax`] of the card in `slot`, if `player` may cast it from the command zone.
#[inline]
pub(super) fn life_owed<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot) -> u8 {
    if !t.can(Capability::CommanderTaxInLife) || !castable(s, player, slot) {
        return 0;
    }
    life_tax(s, t, slot)
}

/// The life `player` would pay beside its other costs to cast the commander in `slot` from the
/// command zone, if it costs some: what the card shows with its mana cost.
pub fn commander_life_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<u8> {
    Some(life_owed(s, t, player, slot)).filter(|&life| life > 0)
}

/// `increase`, with the commander tax on the card in `slot` if `player` may cast it from the
/// command zone. An offer of the cast without paying its mana cost has the tax too, which is an
/// additional cost (see CR 903.8).
#[inline]
pub(super) fn taxed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    increase: u8,
) -> u8 {
    if s.has_command_zone_cards() && castable(s, player, slot) {
        let tax = u8::try_from(tax(s, t, slot)).unwrap_or(u8::MAX);
        increase.saturating_add(tax)
    } else {
        increase
    }
}

/// Pays the life of the tax, if any, and counts the cast of the spell on top of the stack, a commander just cast from the command zone.
/// In a game where a static ability may read the count, the layer results are refreshed for what
/// triggers on the cast.
#[cold]
#[inline(never)]
pub(super) fn count_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let Some(spell) = top(s).object() else {
        return Ok(());
    };
    let owed = life_tax(s, t, spell.slot);
    if owed > 0 {
        let player = top(s).controller();
        life::pay(&mut Game::new(s, t, sink), player, L::Life::from(owed))?;
    }
    s.count_commander_cast(t, spell.slot);
    if t.can(Capability::CountsCommanderCasts) {
        layers::refresh(s, t, sink)?;
    }
    Ok(())
}
