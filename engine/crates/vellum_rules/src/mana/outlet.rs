//! Outlet mana abilities activated at priority (see [CR 605.3b]): mana abilities whose cost
//! sacrifices or taps chosen permanents on the battlefield, with or without `{T}` and with no
//! mana cost.
//!
//! Implements: none. Offers and carries out outlet activations of CR 605.3.
//!
//! [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, AbilityIx, Chosen, ChosenKind, CostAction, ManaColor, ObjectAbility, Prompt, Purpose,
};
use crate::decision::{Candidates, Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{self, Sink};
use crate::state::{AbilityRef, OutletPaid, Pending, PendingTrigger, State, TriggeredAbility};
use crate::table::{Capability, GameTable, outlet_part, outlet_takes};
use vellum_card::Amount;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::reference::Permanent;

use super::changes::{self, Product};
use super::pay::printed::{choose_product, resolve_changed};
use super::solver::lowest_kind;

/// Whether the permanent in `slot` may have to make its mana before an outlet is activated in
/// the same payment: an outlet could sacrifice it (it is in `fodder`), or the amount it makes
/// is counted from the game, so sacrificing another permanent could lower it, as sacrificing a
/// creature lowers "Add {G} for each creature you control". See [CR 605.3a]: "A player may
/// activate an activated mana ability whenever they have priority, whenever they are casting a
/// spell or activating an ability that requires a mana payment, or whenever a rule or effect
/// asks for a mana payment".
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
pub(crate) fn floats_first<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    fodder: Bitboard<L::Slot>,
) -> bool {
    fodder.contains(slot)
        || s.abilities(t, slot).any(|(_, printed)| {
            let mut terms = printed.product().iter();
            terms.any(|term| !matches!(term.amount, Amount::Fixed(_)))
        })
}

/// The permanents `player` may choose to pay `a`'s outlet cost part: those
/// [`crate::casting::parts::candidates_through`] accepts, excluding `slot` itself when the cost both
/// taps the source (`{T}`) and taps a chosen permanent (a permanent cannot be tapped twice).
#[allow(clippy::too_many_arguments)]
pub(super) fn outlet_candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    action: CostAction,
    chosen: &Chosen,
) -> Bitboard<L::Slot> {
    let words = s.ability_words(slot, ability);
    let mut able =
        crate::casting::parts::candidates_through(s, t, player, slot, action, chosen, words);
    if action == CostAction::Tap && a.cost().does(CostAction::Tap) {
        able.remove(slot);
    }
    able
}

/// Begins activating an outlet mana ability at priority: takes the permanents its cost must
/// take without asking, else asks [`Pending::Outlet`] for each.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn begin_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    action: CostAction,
    chosen: &Chosen,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let player = s.controller(slot);
    let able = outlet_candidates(s, t, player, slot, ability, printed, action, chosen);
    pick_outlet(
        s,
        t,
        sink,
        permanent,
        ability,
        printed,
        able,
        Bitboard::EMPTY,
    )
}

/// Goes on choosing the permanents an outlet's cost takes among `able`, with those in `paid`
/// chosen: takes one without asking where the rest of the cost can take no other, or only
/// interchangeable ones, and asks [`Pending::Outlet`] where there is a choice.
#[allow(clippy::too_many_arguments)]
fn pick_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    able: Bitboard<L::Slot>,
    mut paid: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let (_, chosen) = outlet_part(printed).expect("an outlet mana ability");
    let takes = outlet_takes(&chosen);
    while paid.count() < takes {
        let left = able & !paid;
        let offered = crate::engine::collapse(s, left);
        if offered.count() != 1 && s.count_objects(left) != u64::from(takes - paid.count()) {
            s.ask(Pending::Outlet {
                slot: permanent.slot(),
                ability,
                paid: OutletPaid::of(paid),
            });
            return Ok(());
        }
        let next = offered.min(|s| s).expect("an outlet offered can be paid");
        paid.insert(crate::zones::tokens::stack::split_one(s, sink, next)?);
    }
    finish_outlet_pick(s, t, sink, permanent, ability, printed, paid)
}

/// Completes the choice of permanents for an outlet: activates at once when the ability
/// produces one kind of mana, or asks [`Pending::Outlet`] for the color.
fn finish_outlet_pick<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    paid: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let kinds = printed.produces().colors;
    if kinds.is_power_of_two() {
        let color = ManaColor::ALL[lowest_kind(kinds)];
        return activate_outlet(s, t, sink, permanent, ability, printed, paid, color, None);
    }
    s.ask(Pending::Outlet {
        slot: permanent.slot(),
        ability,
        paid: OutletPaid::of(paid),
    });
    Ok(())
}

/// Whether the permanent in `slot` is still there with `ability`, a mana ability of its own
/// that its controller is activating as another player leaves the game. An ability that another
/// permanent grants is named by its place among the granted ones, which may now be another's,
/// so it counts as gone.
#[cold]
pub(crate) fn keeps_own_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    s.permanent_at(slot).is_some()
        && matches!(ability, ObjectAbility::Own(_))
        && s.abilities(t, slot).any(|(own, _)| own == ability)
}

/// The decision for [`Pending::Outlet`]: choosing which permanent pays next, or which color of
/// mana the ability adds once `paid` holds every permanent the cost takes.
#[cold]
#[inline(never)]
pub(crate) fn outlet_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    paid: Bitboard<L::Slot>,
) -> Result<Decision<L>, Full> {
    let player = s.controller(slot);
    let printed = s
        .abilities(t, slot)
        .find(|&(a, _)| a == ability)
        .map(|(_, a)| a)
        .expect("the outlet ability asked about");
    let (action, chosen) = outlet_part(printed).expect("an outlet mana ability");
    let left = outlet_takes(&chosen) - paid.count();
    if left == 0 {
        return crate::interpret::catalog::decision_among(
            t,
            player,
            ChosenKind::Color,
            Prompt::new(Purpose::ManaColor),
            Bitboard::single(slot),
            |_| true,
        );
    }
    let able = outlet_candidates(s, t, player, slot, ability, printed, action, &chosen);
    let offered = crate::engine::collapse(s, able & !paid);
    let purpose = crate::casting::parts::purpose(action, &chosen);
    Ok(Decision {
        player,
        decider: player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(offered),
        prompt: Prompt::new(purpose).most(u16::try_from(left).unwrap_or(u16::MAX)),
        about: Bitboard::EMPTY,
        filter: None,
    })
}

/// Applies the answer to [`Pending::Outlet`].
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn answer_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    mut paid: Bitboard<L::Slot>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let printed = s
        .abilities(t, slot)
        .find(|&(a, _)| a == ability)
        .map(|(_, a)| a)
        .expect("the outlet ability asked about");
    let (action, chosen) = outlet_part(printed).expect("an outlet mana ability");
    if paid.count() < outlet_takes(&chosen) {
        let next = object.expect("a permanent chosen for the outlet");
        let player = s.controller(slot);
        let able = outlet_candidates(s, t, player, slot, ability, printed, action, &chosen);
        paid.insert(crate::zones::tokens::stack::split_one(s, sink, next)?);
        return pick_outlet(s, t, sink, permanent, ability, printed, able, paid);
    }
    let ChosenValue::Color(colors) = crate::interpret::catalog::value(ChosenKind::Color, option)
    else {
        unreachable!("a color among a color's candidates");
    };
    let color = ManaColor::ALL[lowest_kind(colors.0)];
    activate_outlet(s, t, sink, permanent, ability, printed, paid, color, None)
}

/// Activates the outlet mana ability `ability` of the permanent in `slot`, its cost taking the
/// permanents in `paid` and its mana of `color`, in the middle of a payment (see CR 605.3a): the
/// payment's steps chose both.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn activate_paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    paid: Bitboard<L::Slot>,
    color: ManaColor,
    product: Option<Product>,
) -> Result<(), Full> {
    let permanent = s.permanent_at(slot).expect("an outlet on the battlefield");
    let printed = s
        .abilities(t, slot)
        .find(|&(a, _)| a == ability)
        .map(|(_, a)| a)
        .expect("the outlet ability chosen");
    activate_outlet(
        s, t, sink, permanent, ability, printed, paid, color, product,
    )
}

/// Replacement outcomes for an outlet. `None` lets the ordinary activation apply any
/// fixed multiplier or triggered additions.
pub(crate) fn products<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
) -> Result<Vec<Option<Product>>, Full> {
    if t.can(Capability::ManaReplacementOrder)
        && s.has_mana_changes()
        && a.cost().does(CostAction::Tap)
    {
        let changes = changes::matching(s, t, slot)?;
        if changes.can_replace() {
            return Ok(changes
                .products(u64::from(a.produces().amount))
                .into_iter()
                .map(Some)
                .collect());
        }
    }
    Ok(vec![None])
}

/// Pays an outlet mana ability's cost and adds its mana in one event group (see CR 605.3b).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn activate_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    paid: Bitboard<L::Slot>,
    color: ManaColor,
    product: Option<Product>,
) -> Result<(), Full> {
    sink.together();
    let done = activate_outlet_whole(
        s, t, sink, permanent, ability, printed, paid, color, product,
    );
    sink.apart();
    done
}

#[allow(clippy::too_many_arguments)]
fn activate_outlet_whole<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    paid: Bitboard<L::Slot>,
    color: ManaColor,
    product: Option<Product>,
) -> Result<(), Full> {
    let permanent = crate::zones::tokens::stack::split_permanent(s, sink, permanent)?;
    let mut taken = Bitboard::EMPTY;
    for one in paid.sorted(|slot| slot) {
        taken.insert(crate::zones::tokens::stack::split_one(s, sink, one)?);
    }
    let slot = permanent.slot();
    let controller = s.controller(slot);
    let source = permanent.into();
    let words = s.ability_words(slot, ability);
    let (card, face) = s.definition(slot).record(t);
    let (action, chosen) = outlet_part(printed).expect("an outlet mana ability");
    let tapped = printed.cost().does(CostAction::Tap);
    let has_changes = tapped && t.can(Capability::ManaChanges) && s.has_mana_changes();
    let changed = if has_changes {
        let changes = super::changes::matching(s, t, slot)?;
        let product = match product {
            Some(product) => product,
            None => choose_product(s, sink, controller, printed, &changes)?,
        };
        Some((changes, product))
    } else {
        None
    };
    if tapped {
        event::set_tapped(s, t, sink, permanent, true)?;
    }
    match action {
        CostAction::Sacrifice => {
            crate::casting::parts::pay_with_all(s, t, sink, action, &chosen, controller, taken)?;
        }
        CostAction::Tap => {
            for one in taken.sorted(|slot| slot) {
                if let Some(target) = s.permanent_at(one) {
                    event::set_tapped(s, t, sink, target, true)?;
                }
            }
        }
        CostAction::Untap
        | CostAction::Discard
        | CostAction::Exile
        | CostAction::Reveal
        | CostAction::RemoveCounter(_)
        | CostAction::RemoveCounters(..)
        | CostAction::PutCounters(..)
        | CostAction::Choose
        | CostAction::Exert
        | CostAction::ReturnToHand => {
            unreachable!("an outlet cost only sacrifices or taps a permanent")
        }
    }
    let index = match ability {
        ObjectAbility::Own(i) | ObjectAbility::Merged(_, i) => i,
        ObjectAbility::Granted(_) | ObjectAbility::Lent(..) => AbilityIx::new(0),
    };
    let activation = || PendingTrigger {
        of: AbilityRef {
            source: Some(source),
            controller: controller.into(),
            ability: TriggeredAbility::own(index),
            card,
            face,
        },
        ..PendingTrigger::default()
    };
    if let Some((changes, product)) = changed {
        resolve_changed(
            s,
            t,
            sink,
            activation,
            printed,
            color,
            Some(words),
            &changes,
            product,
        )?;
    } else {
        crate::interpret::mana_ability(s, t, sink, activation, printed, color, Some(words))?;
    }
    if tapped && t.listens_anywhere().hears(event::EventKind::TappedForMana) {
        crate::stack::trigger::tapped_for_mana(s, t, source, controller)?;
    }
    Ok(())
}
