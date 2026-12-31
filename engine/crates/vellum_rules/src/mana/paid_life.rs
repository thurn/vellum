//! Life that an effect lets a player pay for mana whenever they could activate a mana ability, as
//! "Until end of turn, any time you could activate a mana ability, you may pay 1 life. If you do,
//! add {C}." does ([`Governed::PayLifeForMana`]).
//!
//! A payment is no activated ability: no object is its source, so nothing that stops or watches
//! activations applies to it, and it uses no stack. It may be made whenever a mana ability may be
//! activated (see [CR 605.3a]): "A player may activate an activated mana ability whenever they have
//! priority, whenever they are casting a spell or activating an ability that requires a mana
//! payment, or whenever a rule or effect asks for a mana payment". So it is an option at priority
//! for a player who taps ahead ([`options`]), and a source with no permanent for a cost being paid
//! (`mana::rich`'s `paid_life`), as often as the player has the life. Nothing here is read in a
//! game whose cards say no such thing ([`possible`]).
//!
//! Implements: none. Offers and carries out what a rule change lets a player pay (see CR 611.2a).
//!
//! [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a

use vellum_card::Governed;
use vellum_card::mana::SymbolCount;
use vellum_kernel::UnsignedNumber;

use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::profile::Payment;
use crate::replacement::event::Sink;
use crate::state::{Pending, RuleKind, State};
use crate::table::GameTable;

use super::remembered::Paying;
use super::toll::Toll;

/// Whether some card of the game has such a rule.
#[inline]
pub(crate) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::PayLifeForMana).is_empty()
}

/// Each payment `player` may make now, the life and the mana it adds, however little life they
/// have. Two effects that say the same thing let them do nothing more than one does.
pub(crate) fn offers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (u8, ManaColor)> {
    let in_force = (s.rules_for(player)).common(t.rules_of(RuleKind::PayLifeForMana));
    let mut offers: Vec<(u8, ManaColor)> = Vec::new();
    for id in in_force.iter() {
        if let Governed::PayLifeForMana { life, color } = t.rule(id).what
            && let color = super::recolored(s, t, player, color)
            && !offers.contains(&(life, color))
        {
            offers.push((life, color));
        }
    }
    offers.into_iter()
}

/// The life `player` may pay so for what `paying` is for. A rollout's player who has yet to choose
/// what to do keeps 1 life: an agent that plays by itself is offered no spell that only its last
/// life pays for. Once it has begun to pay, all of the life counts, so that whatever was offered
/// under another profile can still be paid for.
pub(crate) fn spendable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
) -> u64 {
    paying
        .life_for_mana(s, t, player)
        .saturating_sub(keeps_last(s).into())
}

/// Whether [`spendable`] leaves out the last life.
fn keeps_last<L: Layout>(s: &State<L>) -> bool {
    s.profile().payment == Payment::Greedy && matches!(s.pending(), Pending::None)
}

/// Adds to `out` an option for each payment `player` has the life for: what priority offers beside
/// the permanents' mana abilities (`mana::standalone_options`). A list these would fill takes as
/// many as fit, as paying ahead is never needed.
#[cold]
#[inline(never)]
pub(super) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) {
    let have = spendable(s, t, player, Paying::NOTHING);
    for (life, color) in offers(s, t, player) {
        if u64::from(life) <= have && out.push(Opt::PayLifeForMana { life, color }).is_err() {
            return;
        }
    }
}

/// The most mana that `player`'s life pays for so.
#[cold]
#[inline(never)]
pub(super) fn most_made<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
) -> u64 {
    let have = spendable(s, t, player, paying);
    offers(s, t, player)
        .map(|(life, _)| have / u64::from(life))
        .fold(0, u64::saturating_add)
}

/// `player` pays `life` life and adds one mana of `color`, which is from no source.
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    life: u16,
    color: ManaColor,
) -> Result<(), Full> {
    super::production::pay_cost_toll(s, t, sink, player, Toll { life, energy: 0 })?;
    let one = 1u8.into();
    let added = s.add_mana(player, None, color, one)?;
    sink.note_from(None, added);
    super::remembered::mark(s, t, player, None, color, one)?;
    crate::continuous::layers::refresh(s, t, sink)
}

/// `player` makes a payment that priority offered ([`options`]).
#[cold]
#[inline(never)]
pub(crate) fn pay_at_priority<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    life: u8,
    color: ManaColor,
) -> Result<(), Full> {
    // The player who had priority keeps it, as after a mana ability (see CR 117.3c).
    s.reset_passes();
    sink.together();
    let paid = pay(s, t, sink, player, life.into(), color);
    sink.apart();
    paid
}

/// Whether an effect lets `player` pay life for mana ([`offers`]).
#[inline]
pub fn offers_life_for_mana<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    possible(t) && offers(s, t, player).next().is_some()
}

/// Whether `player` may pay life for mana ([`offers`]) and paying `cost` now would leave them with
/// none, which a rollout never chooses to do.
#[inline]
pub fn takes_last_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
) -> bool {
    possible(t) && !cost.is_zero() && needs_last_life(s, t, player, cost)
}

#[cold]
#[inline(never)]
fn needs_last_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
) -> bool {
    // One life more is owed, unless it is left out already.
    let life = u16::from(!keeps_last(s));
    let kept = Paying::NOTHING.owing_all(Toll { life, energy: 0 });
    offers(s, t, player).next().is_some()
        && !super::payable(s, t, player, cost, Bitboard::EMPTY, kept)
            .unwrap_or_else(|_| super::assumed_payable())
}
