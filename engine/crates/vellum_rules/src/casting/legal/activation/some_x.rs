//! Whether an ability whose X counts or limits its targets can be activated with some X.
//!
//! Implements: none. Reads the cost, the mana and the targets for the parent module.

use crate::bitboard::Bitboard;
use crate::card::{Ability, CostAction, CostPart, Measure, ObjectAbility};
use crate::continuous::rule_change::CastProbe;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

use super::super::super::parts;
use super::super::super::targets::{Itself, x::XTargets};
use super::super::super::x_options::resources_cover_x;
use super::super::Situation;
use super::activation_payable;

/// Whether some X the player can pay for gives each target of `a`, an ability of the object in
/// `slot` with a target that X counts or compares with, something legal to choose: X is announced
/// before the targets (see [CR 601.2c], which [CR 602.2b] applies to an ability), so the ability
/// can be activated if any such X completes it. A cost of exactly X objects, as "Tap X untapped
/// Knights you control", allows no larger X than there are objects to pay it, or counters on them
/// where it removes X of those, beside the mana.
///
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
/// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
#[cold]
#[inline(never)]
pub(super) fn some_x_has_targets<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    let player = now.player;
    let words = s.ability_words(t, slot, ability);
    let source = Some(s.object_ref(slot));
    let most = a.cost().exactly_x().map(|(action, chosen)| {
        let chosen = parts::beside_source(action, chosen, a.cost().parts());
        let able = parts::candidates_through(s, t, player, slot, action, &chosen, words);
        parts::most_x(s, t, able, action)
    });
    let itself = Itself::default();
    let Some(targets) = XTargets::of_ability(s, t, a, player, itself, source, words) else {
        return false;
    };
    let least = u64::from(a.least_x());
    // The mana for the least X was checked already. Only an {X} in it, or X permanents to tap that
    // could make some of it, asks for more.
    let same_mana = a.cost().mana.x == 0 && most.is_none();
    let payable = |x: u64| {
        most.is_none_or(|most| x <= most)
            && resources_cover_x(s, t, player, Some(slot), a.cost(), x)
            && (x == least || same_mana || activation_payable(s, t, now, slot, ability, a, x))
    };
    let probe = CastProbe::new();
    (targets.boundaries(least).into_iter()).any(|x| {
        targets
            .allows(x, &probe, &mut |_| Ok(payable(x)))
            .unwrap_or(true)
    })
}

/// Whether enough objects can pay a cost of exactly X of them for the least X the ability
/// allows, as "Exile X creature cards from your graveyard" with "X can't be 0" needs one
/// ([CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
/// fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn least_x_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
    words: crate::card::Words,
) -> bool {
    a.cost().exactly_x().is_none_or(|(action, chosen)| {
        let chosen = parts::beside_source(action, chosen, a.cost().parts());
        let able = parts::candidates_through(s, t, player, slot, action, &chosen, words);
        parts::most_x(s, t, able, action) >= u64::from(a.least_x())
    })
}

/// Whether the permanent in `slot` has the counters for the least X of `a`, where its cost removes
/// "one or more" of them ([CR 118.3]): "A player can't pay a cost without having the necessary
/// resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn least_counters_there<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> bool {
    a.cost().removes_x().is_none()
        || resources_cover_x(s, t, player, Some(slot), a.cost(), a.least_x().into())
}

/// The permanents a cost may tap for a part that taps a number of them.
pub(super) enum Taps<L: Layout> {
    /// Any this many of these.
    Any(Bitboard<L::Slot>, u16),
    /// Two of these that share a creature type.
    Pair(Bitboard<L::Slot>),
}

impl<L: Layout> Taps<L> {
    /// Whether they can be left out of the mana payment so that `pays` still covers it, asked with
    /// the permanents that may not tap for mana, `spent` among them ([`parts::tap_beside_mana`]).
    pub(super) fn beside_mana(
        self,
        s: &State<L>,
        t: &GameTable,
        spent: Bitboard<L::Slot>,
        pays: &impl Fn(&State<L>, Bitboard<L::Slot>) -> bool,
    ) -> Result<bool, Full> {
        match self {
            Self::Any(able, n) => parts::tap_beside_mana(s, able, n, spent, pays),
            Self::Pair(able) => parts::shared_type::beside_mana(s, t, able, spent, pays),
        }
    }
}

/// The permanents that the cost of `a`, the `ability` of the object in `slot`, may tap for the part
/// that taps a number of them, and that number with `x` as its X. None without such a part.
#[inline]
pub(super) fn taps_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    x: u64,
) -> Option<Taps<L>> {
    a.cost().parts().iter().find_map(|part| {
        let CostPart::Chosen(CostAction::Tap, chosen) = part else {
            return None;
        };
        let n = if let Measure::Count(n) = chosen.measure {
            Some(u16::from(n))
        } else if chosen.measure == Measure::ExactlyX {
            Some(u16::try_from(x).unwrap_or(u16::MAX))
        } else if matches!(chosen.measure, Measure::SharedCreatureType(_)) {
            None
        } else {
            return None;
        };
        let chosen = parts::beside_source(CostAction::Tap, chosen, a.cost().parts());
        let words = s.ability_words(t, slot, ability);
        let able = parts::candidates_through(s, t, player, slot, CostAction::Tap, &chosen, words);
        Some(n.map_or(Taps::Pair(able), |n| Taps::Any(able, n)))
    })
}
