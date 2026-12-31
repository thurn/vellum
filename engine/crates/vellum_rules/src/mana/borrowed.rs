//! Lands that a player taps for mana though they don't control them, as "you may tap lands you don't
//! control for mana. Spend this mana only to cast spells." lets them
//! ([`vellum_card::Governed::TapOthersLandsForMana`]). To tap a land for mana is to activate a mana
//! ability of it with {T} in its cost (see [CR 106.12]): "To 'tap [a permanent] for mana' is to
//! activate a mana ability of that permanent that includes the {T} symbol in its activation cost."
//! Those abilities of an untapped land are offered at priority beside the player's own
//! ([`options`]). No payment plans one, so what the player can cast never counts them.
//!
//! The player who activates the ability controls it (see [CR 602.2a]), so that player pays its costs
//! and gets the mana. An ability that triggers on a player tapping a land for mana
//! sees that player too, and "its controller adds" is still the land's ([`add_for_controller`]).
//!
//! Every function here but [`possible`] is asked only where a card has the rule.
//!
//! Implements: none. Offers and carries out activations that `mana::pay` implements.
//!
//! [CR 106.12]: https://yawgatog.com/resources/magic-rules/#R10612
//! [CR 602.2a]: https://yawgatog.com/resources/magic-rules/#R6022a

use crate::card::{
    Ability, AbilityIx, AbilityKind, CostAction, INTRINSIC_MANA, ManaColor, ObjectAbility, Prompt,
    Purpose, Types, Words,
};
use crate::continuous::ability_cost::is_raised;
use crate::continuous::rule_change::{tap_abilities_banned, too_new_to_tap};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{Derived, ManaPool, ObjectRef, State};
use crate::table::{Capability, GameTable, is_simple, is_sorcery_mana};
use vellum_kernel::mana_memory::RememberedMana;
use vellum_kernel::reference::Permanent;
use vellum_kernel::rule_changes::RuleKind;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::pool::FundsCell;
use super::solver::lowest_kind;
use super::sources::locked;
use super::{KINDS, changes, remembered, toll, types};

/// Whether a card of the game lets a player tap other players' lands for mana.
#[inline]
pub(crate) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::TapsOthersLands).is_empty()
}

/// Whether the game has a way for a player to tap for mana a permanent they don't control: this rule,
/// or an ability that others may activate.
#[inline]
pub(crate) fn others_may_tap(t: &GameTable) -> bool {
    possible(t) || t.can(Capability::OpponentsActivate)
}

/// Whether `player` may tap lands they don't control for mana now.
#[inline]
pub(super) fn applies<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    possible(t) && in_force(s, t, player)
}

#[cold]
#[inline(never)]
fn in_force<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let of_kind = t.rules_of(RuleKind::TapsOthersLands);
    !s.rules_for(player).common(of_kind).is_empty()
}

/// Whether the permanent in `slot` is a land that another player controls and `player` may tap for
/// mana, tapped or not.
#[inline]
pub(crate) fn may_tap<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot) -> bool {
    applies(s, t, player)
        && s.object(slot).on_battlefield()
        && s.controller(slot) != player
        && s.types(t, slot).intersects(Types::LAND)
}

/// The player who activates a mana ability of the permanent in `slot` at priority: its controller,
/// or the player with priority for a land of another player that they may tap.
#[inline]
pub(super) fn activator<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Seat {
    let priority = s.turn().priority();
    if may_tap(s, t, priority, slot) {
        priority
    } else {
        s.controller(slot)
    }
}

/// Whether the permanent in `slot` can be tapped for a cost now, whoever pays it.
fn is_free<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, d: &Derived<L>) -> bool {
    !s.object(slot).is_tapped()
        && !too_new_to_tap(s, t, slot, d)
        && !tap_abilities_banned(s, t, slot)
}

/// The kinds of mana that the mana abilities of the basic land types of the land in `slot` make for
/// `player`, where nothing but {T} and life is in their cost.
fn intrinsic<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot) -> u8 {
    if is_raised(s, t, player, slot, &INTRINSIC_MANA[0]) || !toll::can_pay_added(s, t, player, slot)
    {
        return 0;
    }
    s.intrinsic_mana(t, slot)
}

/// Whether `a` is one that [`options`] offers as the mana of a basic land type in `kinds`: "{T}: Add
/// {G}" of a Forest.
fn is_basic(a: &Ability, kinds: u8) -> bool {
    let made = a.produces().colors;
    is_simple(a)
        && a.spend().is_none()
        && a.condition().is_none()
        && a.produces().amount == 1
        && made.is_power_of_two()
        && made & !kinds == 0
}

/// Whether `player` can activate now `ability` of the land in `slot`, `a`, which can be tapped. A
/// player can't sacrifice a permanent they don't control (see CR 701.21a), so an ability that
/// sacrifices the land is not one of them.
fn can_activate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
    funds: &FundsCell<L>,
) -> bool {
    a.kind() == AbilityKind::Mana
        && a.cost().does(CostAction::Tap)
        && !a.cost().does(CostAction::Sacrifice)
        && !a.is_for_others()
        && (!is_sorcery_mana(a) || crate::casting::sorcery_timing(s, player))
        && super::counted::has_counters(s, slot, a)
        && super::tapped_x::can_pay(s, t, player, slot, (ability, a))
        && super::raised::can_pay_rest(s, t, player, slot, (ability, a), funds)
}

/// Whether `ability` of the permanent in `slot` is a mana ability that the player with priority
/// activates though they don't control it. An option names the land's own mana by its color.
pub(super) fn offers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    may_tap(s, t, s.turn().priority(), slot)
        && s.abilities(t, slot).any(|(id, a)| {
            id == ability && a.kind() == AbilityKind::Mana && a.cost().does(CostAction::Tap)
        })
}

/// Adds to `out` the ways `player` can tap each land they don't control for mana, one for each set of
/// interchangeable lands: the kinds of mana of its basic land types, and each other mana ability with
/// {T} in its cost by its place. A list these would fill takes as many as fit, as tapping ahead is
/// never needed.
#[cold]
#[inline(never)]
pub(super) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) {
    let lock = locked(s, t, player);
    let funds = FundsCell::new();
    let lands = s
        .permanents_with_derived()
        .filter(|&(slot, d)| {
            may_tap(s, t, player, slot) && is_free(s, t, slot, d) && !lock.stops(slot, d)
        })
        .map(|(slot, _)| slot)
        .collect();
    let lands = crate::engine::collapse(s, lands);
    let _full = Candidates::<L>::extend_options(out, lands, |out, slot| -> Result<(), Full> {
        let kinds = intrinsic(s, t, player, slot);
        for k in (0..KINDS).filter(|k| kinds & (1 << k) != 0) {
            let color = ManaColor::ALL[k];
            out.push(Opt::Mana { slot, color })?;
        }
        for (ability, a) in s.abilities(t, slot) {
            if !is_basic(a, kinds) && can_activate(s, t, player, slot, (ability, a), &funds) {
                out.push(Opt::Activate { slot, ability })?;
            }
        }
        Ok(())
    });
}

/// Taps `permanent` for `color` as a player with priority chose to ([`super::activate`]): for a land
/// they don't control, by the mana ability of its basic land type (see [CR 305.6]).
///
/// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
pub(crate) fn activate_at_priority<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    color: ManaColor,
) -> Result<(), Full> {
    if !may_tap(s, t, s.turn().priority(), permanent.slot()) {
        return super::activate(s, t, sink, permanent, color);
    }
    super::limits::note_activated(s, t, permanent.slot())?;
    let printed = &INTRINSIC_MANA[color.index()];
    // It is no ability of the face, and its place is read only for the words of the land's own.
    let own = ObjectAbility::Own(AbilityIx::new(u8::MAX));
    super::production::activate_product(s, t, sink, permanent, own, printed, 0)
}

/// What each unit of mana remembers that `printed` of the permanent in `slot` makes for `player`:
/// the restriction of the ability ([`remembered::made_by`]), and for a land they don't control, that
/// the mana is spent only to cast spells.
pub(super) fn restricted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (player, slot): (Seat, L::Slot),
    printed: &Ability,
    words: &Words,
) -> Result<Option<RememberedMana<L>>, Full> {
    if may_tap(s, t, player, slot) && !printed.is_for_others() {
        return remembered::made_for_spells(s, t, slot, printed, words).map(Some);
    }
    remembered::made_by(s, t, slot, printed, words)
}

/// Has the mana that `player` has beyond `before` remember what `restricted` says, if anything: that
/// of an ability of `source` whose instructions added it as mana that remembers nothing.
pub(super) fn restrict_since<L: Layout>(
    s: &mut State<L>,
    (source, player): (ObjectRef<L>, Seat),
    before: ManaPool<L>,
    restricted: Option<RememberedMana<L>>,
) -> Result<(), Full> {
    let Some(restricted) = restricted else {
        return Ok(());
    };
    let now = s.player(player).mana().amounts();
    for ((color, now), had) in ManaColor::ALL.into_iter().zip(now).zip(before.amounts()) {
        let Some(added) = now.to_u64().checked_sub(had.to_u64()).filter(|&n| n > 0) else {
            continue;
        };
        let amount = L::Mana::try_from_u64(added).ok_or(Full::here())?;
        s.spend_mana(player, color, amount);
        for _ in 0..added {
            // The event that said the mana was added stands.
            let _told = s.add_remembered_mana(
                player,
                Some(source),
                RememberedMana {
                    color,
                    ..restricted
                },
            )?;
        }
    }
    Ok(())
}

/// Adds the mana of the triggered mana abilities that say "its controller adds" for the controller
/// of the permanent `source`, which `player` tapped for mana of `kinds` though they don't control it. The
/// controller chooses the types left open.
pub(super) fn add_for_controller<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (source, player): (ObjectRef<L>, Seat),
    kinds: u8,
) -> Result<(), Full> {
    let changes_mana = t.can(Capability::ManaChanges) && s.has_mana_changes();
    let applies = others_may_tap(t) && changes_mana && s.is_current(source);
    if !applies || s.controller(source.slot) == player {
        return Ok(());
    }
    let slot = source.slot;
    let controller = s.controller(slot);
    let changes = changes::for_its_controller(s, t, (player, slot))?;
    let mut extra = changes.fixed;
    for (k, n) in changes.if_produced.into_iter().enumerate() {
        if kinds & (1 << k) != 0 {
            extra[k] = extra[k].checked_add(n).ok_or(Full::here())?;
        }
    }
    if let Some(to) = changes.added_as.color {
        for (k, n) in changes.added_as.if_produced.into_iter().enumerate() {
            if kinds & (1 << k) != 0 {
                let extra = &mut extra[to.index()];
                *extra = extra.checked_add(n).ok_or(Full::here())?;
            }
        }
    }
    let as_color = changes::kinds_as(changes.added_as.color, kinds);
    let choices = [
        (changes.type_produced, kinds),
        (changes.added_as.type_produced, as_color),
        (changes.any_color, changes::ANY_COLOR_KINDS),
    ];
    for (n, among) in choices {
        for _ in 0..n {
            let color = if among.is_power_of_two() {
                ManaColor::ALL[lowest_kind(among)]
            } else {
                let prompt = Prompt::new(Purpose::ManaColor);
                let d = types::question(t, controller, slot, among, prompt)?;
                let choice = crate::replacement::answer(s, sink, &d)?;
                types::answered(d.candidates.option(choice))
            };
            let made = &mut extra[color.index()];
            *made = made.checked_add(1).ok_or(Full::here())?;
        }
    }
    changes::add_extra(s, sink, source, controller, extra)
}
