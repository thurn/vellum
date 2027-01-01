//! Whether a mana ability may be activated now: its "Activate only if" restrictions, and the
//! limit of a mana ability that can be activated only once, or only once each turn.
//!
//! Implements: none. Reads for the mana solver the limits the casting module implements.

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, AbilityKind, Act, CostAction, FaceAbility, INTRINSIC_MANA, Limit, ObjectAbility,
    Types, Words,
};
use crate::continuous::ability_cost::{is_raised, mana_ability_begun, mana_life_added};
use crate::continuous::rule_change;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{PendingTrigger, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::memos::ObjectMarks;

/// Whether `player` may activate a mana ability of the permanent in `slot` now (see
/// [CR 602.5](https://yawgatog.com/resources/magic-rules/#R6025)): "A player can't begin to
/// activate an ability that's prohibited from being activated." Its "Activate only if you
/// control" and its "Activate only if [condition]" ([`Ability::condition`]) are read through
/// the words `words` returns, the second out of line, since only a game with such a card reads
/// one. The words are read only for an ability with one of the two, since most mana abilities
/// have neither. Whether a mana ability with an activation limit was activated is
/// [`used_up`]'s, asked only where such an ability can be activated: as a planned source and
/// as an option at priority.
#[inline]
pub(super) fn allowed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
    player: Seat,
    words: impl FnOnce() -> Words,
) -> bool {
    // A permanent that can't be sacrificed can't pay a cost that sacrifices it (see CR 118.3).
    if a.cost().does(CostAction::Sacrifice)
        && rule_change::cant_sacrifice_to_pay(s, t, player, slot)
    {
        return false;
    }
    if a.only_if_you_control().is_none() && a.condition().is_none() {
        return true;
    }
    restrictions_met(s, t, slot, a, player, words())
}

/// Whether the "Activate only if" clauses of `a` that [`allowed`] reads hold. "You" is the player who
/// would activate it (see CR 602.2a), who may be another than the permanent's controller. Apart
/// from it, so that this is compiled once for each layout and not for every caller's `words`.
#[inline(never)]
fn restrictions_met<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
    player: Seat,
    words: Words,
) -> bool {
    a.only_if_you_control().is_none_or(|f| {
        s.battlefield()
            .iter()
            .any(|&other| s.controller(other) == player && f.matches(s, t, other, player, &words))
    }) && a.condition().is_none_or(|condition| {
        crate::interpret::holds_for_activator(s, t, slot, player, condition, words)
    })
}

/// Whether `a`, the ability `ability` of the permanent in `slot`, has an activation limit it has
/// reached: only once, and it was activated (see [CR 702.177a]): "'Exhaust — [Cost]: [Effect]'
/// means '[Cost]: [Effect]. Activate only once.'", or only once each turn, and it was activated
/// this turn (see [CR 602.5b]): "If an activated ability has a restriction on its use (for
/// example, 'Activate only once each turn'), the restriction continues to apply to that object
/// even if its controller changes." So does one that allows two or three activations each turn. A mana ability with a limit is planned in sequence
/// (`crate::table::is_planned`), never a plain source. The use is kept under the
/// ability's [`AbilityKey`], so a limited ability the permanent was granted, has from a card
/// under it or was lent is limited as its own is, and apart from its own at the same index.
/// An exhaust ability that an effect lets the player activate again
/// ([`rule_change::exhausts_again`]) has not reached its limit.
///
/// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
/// [CR 702.177a]: https://yawgatog.com/resources/magic-rules/#R702177a
#[inline]
pub(super) fn used_up<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    let limit = s.activation_limit(t, ability, a);
    if limit == Limit::None {
        return false;
    }
    if limit == Limit::Exhaust {
        s.used_once(t, slot, ability) && !again(s, t, slot)
    } else if limit == Limit::PowerUp {
        !crate::continuous::rule_change::power_up_open(s, t, s.controller(slot), slot, ability)
    } else if limit.is_once() {
        s.used_once(t, slot, ability)
    } else if matches!(limit, Limit::TwiceEachTurn | Limit::ThriceEachTurn) {
        s.uses_left_this_turn(t, slot, limit, ability) == Some(0)
    } else {
        s.used_this_turn(t, slot, ability)
    }
}

/// How often one payment may activate `ability` of the permanent in `slot`, which `limit` limits
/// and which has not reached that limit ([`used_up`]): as often as it has uses left this turn, and
/// once for a limit that is no number of uses each turn.
#[inline]
pub(super) fn uses_left<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    limit: Limit,
) -> u64 {
    if limit == Limit::ThriceEachTurn {
        s.uses_left_this_turn(t, slot, limit, ability).unwrap_or(1)
    } else {
        1
    }
}

/// Whether `a`, the ability `ability` of a permanent, is a mana ability that prints no activation
/// limit and has one from the effect that lends it ([`vellum_card::Lends::ActivatedOnceEachTurn`]).
/// The solver plans such an ability in sequence, as it does one that prints a limit
/// (`crate::table::is_planned`). One that uses up its source is left where it is: it can't be
/// activated twice in any case.
#[inline]
pub(super) fn is_limited_loan<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    matches!(ability, ObjectAbility::Lent(..))
        && a.kind() == AbilityKind::Mana
        && !a.consumes_permanent()
        && a.limit() == Limit::None
        && s.activation_limit(t, ability, a) != Limit::None
}

/// Whether a static ability makes a mana ability of the permanent in `slot`, or an intrinsic one
/// of its basic land types, cost mana that its card doesn't say, as "Activated abilities of
/// sources with the chosen name cost {2} more to activate" does, or life, as "Mana abilities of
/// this land cost an additional 1 life to activate." does. Asked only in a game with
/// [`Capability::ActivationTax`]: only the planner of priced mana abilities plans such a source.
#[cold]
#[inline(never)]
pub(super) fn is_taxed<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let Some(player) = s.controller_or_owner(slot) else {
        return false;
    };
    let intrinsic = s.intrinsic_mana(t, slot);
    (s.abilities(t, slot).map(|(_, a)| a))
        .filter(|a| a.kind() == AbilityKind::Mana)
        .chain((intrinsic != 0).then_some(&INTRINSIC_MANA[0]))
        .any(|a| is_raised(s, t, player, slot, a) || mana_life_added(s, t, slot) > 0)
}

/// Whether an effect lets the controller of the permanent in `slot` activate its exhaust
/// abilities again.
#[cold]
#[inline(never)]
fn again<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    (s.controller_or_owner(slot)).is_some_and(|player| rule_change::exhausts_again(s, t, player))
}

/// What activating a mana ability does to the exhaust abilities a payment may still activate
/// where an effect lets the player activate them again as long as they haven't activated one this
/// turn (see [CR 702.177b]): "Such an effect allows that action only if you haven't begun to
/// activate an exhaust ability this turn."
///
/// [CR 702.177b]: https://yawgatog.com/resources/magic-rules/#R702177b
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum ExhaustUse {
    /// It is no exhaust ability.
    #[default]
    None,
    /// An exhaust ability not activated before: such an effect lets no other be activated
    /// again after it.
    First,
    /// One activated before, which only such an effect lets be activated again, before any
    /// other exhaust ability.
    Again,
}

impl ExhaustUse {
    pub(super) fn of<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        ability: ObjectAbility,
        a: &Ability,
    ) -> ExhaustUse {
        if a.limit() != Limit::Exhaust {
            ExhaustUse::None
        } else if s.used_once(t, slot, ability) {
            ExhaustUse::Again
        } else {
            ExhaustUse::First
        }
    }
}

/// Records that a mana ability of the permanent in `slot` began to be activated: of an artifact, in
/// a game with a card about the first activated ability of an artifact each turn
/// ([`vellum_card::CostedAbilities::FirstEachTurn`]), and of a planeswalker, in a game with a card
/// that asks ([`vellum_card::Filter::ActivatedThisTurn`]). Any other permanent is left out, since a
/// land is tapped for mana every turn and no card asks it of one.
#[inline]
pub(super) fn note_activated<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<(), Full> {
    mana_ability_begun(s, t, slot)?;
    if t.can(Capability::ReadsActivated)
        && s.object(slot).on_battlefield()
        && s.types(t, slot).intersects(Types::PLANESWALKER)
    {
        s.mark(slot, ObjectMarks::ACTIVATED_THIS_TURN)?;
    }
    Ok(())
}

/// Records that `ability` of the permanent in `slot`, if it is a mana ability with an activation
/// limit, began to be activated, so it is not activated again (see [CR 702.177a]): "Activate only
/// once.", or not again this turn. An exhaust ability is counted, and abilities trigger on its
/// activation.
///
/// [CR 702.177a]: https://yawgatog.com/resources/magic-rules/#R702177a
#[inline]
pub(super) fn mark_used<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> Result<(), Full> {
    note_activated(s, t, slot)?;
    let limit = s.activation_limit(t, ability, a);
    if limit == Limit::None {
        return Ok(());
    }
    s.mark_limited_use(t, slot, limit, ability)?;
    if limit == Limit::Exhaust
        && let Some(player) = s.controller_or_owner(slot)
    {
        rule_change::exhaust_begun(s, t, player)?;
        if t.listens_anywhere().hears(EventKind::Acted) {
            crate::stack::trigger::player_acted(s, t, player, Act::ActivatesExhaustMana)?;
        }
    }
    Ok(())
}

/// Lets abilities trigger on `player` beginning to activate `ability`, `a`, of the object in `slot`
/// with `x` announced, if it has {X} in its cost ([`Act::ActivatesManaWithX`]). Called before its
/// cost is paid, in a game whose cards watch mana abilities being activated.
#[inline]
pub(super) fn note_x<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (player, slot): (Seat, L::Slot),
    (ability, a): (ObjectAbility, &Ability),
    x: u8,
) -> Result<(), Full> {
    if t.can(Capability::WatchesManaActivations) && a.cost().has_x_symbol() {
        let x = L::Count::from(x);
        crate::stack::trigger::x_mana_ability_activated(s, t, player, slot, ability, x)?;
    }
    Ok(())
}

/// [`mark_used`] and [`note_x`], for an ability that a payment plan activates.
pub(super) fn begin_planned<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (player, slot): (Seat, L::Slot),
    (ability, a): (ObjectAbility, &Ability),
    x: u8,
) -> Result<(), Full> {
    mark_used(s, t, slot, ability, a)?;
    note_x(s, t, (player, slot), (ability, a), x)
}

/// Records, for a mana ability that asks how often it was activated this turn
/// ([`vellum_card::Condition::ActivatedAtLeastThisTurn`]), that the permanent `activation` is of
/// began to activate it. Called as its instructions are about to be followed, which each
/// activation does once, whether a player began it or a payment planned it (see [CR 605.3b]):
/// "An activated mana ability doesn't go on the stack".
///
/// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
#[inline]
pub(crate) fn note_counted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    activation: &PendingTrigger<L>,
    ability: &'static Ability,
) -> Result<(), Full> {
    if t.can(Capability::CountsResolutions)
        && let Some(most) = ability.counts_activations()
        && let Some(source) = activation.of.source
        && s.is_current(source)
        && s.permanent_at(source.slot).is_some()
        && let Some(index) = activation.of.ability.face_ability()
    {
        s.note_activation(source.slot, activation.of.card, index.number(), most)?;
    }
    Ok(())
}

/// The sources of `n` activations of the like mana abilities of `members`, where those count
/// their activations: each is the one activated least this turn, so that no permanent is
/// activated for the time that costs it something while another could be. None where no member
/// counts.
#[cold]
#[inline(never)]
pub(super) fn least_activated<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    members: Bitboard<L::Slot>,
    n: u8,
) -> Option<Vec<L::Slot>> {
    if !t.can(Capability::CountsResolutions) {
        return None;
    }
    let mut uses = Vec::new();
    for slot in members.one_per_stack().sorted(|slot| slot) {
        let card = s.definition(slot).record(t).0;
        let counted = s.abilities(t, slot).find_map(|(ability, a)| {
            a.counts_activations()?;
            match ability {
                ObjectAbility::Own(index) | ObjectAbility::Merged(_, index) => Some(index),
                ObjectAbility::Granted(_)
                | ObjectAbility::Lent(..)
                | ObjectAbility::CardGrant(_) => None,
            }
        })?;
        uses.push((
            s.triggered_this_turn(slot, card, FaceAbility::Own(counted).number()),
            slot,
        ));
    }
    (0..n)
        .map(|_| {
            let least = uses.iter_mut().min_by_key(|one| **one)?;
            least.0 += 1;
            Some(least.1)
        })
        .collect()
}
