//! Applies each answer to a part of a cost paid with objects: the object picked pays at once, or
//! joins those that pay together once the last is picked.
//!
//! Implements: none. Pays the parts the parent module declares.

use super::decision::{choices, end_substitutes, pay_with};
use super::eligibility::power_of;
use super::paid::{keeps_paid, record_paid};
use super::{
    Bitboard, CastStep, Casting, CostAction, Full, GameTable, Layout, Measure, Opt, Pending, Sink,
    State, Zone, among, convoke, mana, materials, part_at, part_being_paid, pay, pay_with_all,
    remember_cost_pick, step, substitute_options, top, totals,
};
use crate::layout::Queue as _;
use vellum_kernel::Number as _;

/// Taps one creature for a part measured in total power, as crewing or saddling does, and
/// returns the power still needed. See CR 702.122b: "A creature 'crews a Vehicle' when it's
/// tapped to pay the cost to activate a Vehicle's crew ability." The power left floors at 0
/// once met.
fn pay_with_power<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    slot: L::Slot,
    left: u8,
) -> Result<u8, Full> {
    let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    let power = power_of(s, slot);
    pay_with(s, t, sink, action, slot)?;
    crate::stack::trigger::tapped_for_mount(s, t, slot)?;
    Ok(left - u8::try_from(power.min(u64::from(left))).expect("bounded by the remaining cost"))
}

/// Applies an answer to [`CastStep::Objects`] for a part paid with objects.
#[allow(clippy::too_many_lines)] // One exhaustive match, an arm for each measure.
pub(super) fn pay_with_object<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let (action, chosen) = part_being_paid(t, top(s), &c);
    if let Some(kind) = among::removes(action) {
        let slot = object.expect("a permanent to take a counter from");
        return among::perform(s, t, sink, c, kind, slot);
    }
    let mut paying = step(&c);
    match chosen.measure {
        Measure::CardTypes(_) | Measure::TotalManaValue(_) => {
            return totals::perform(s, t, sink, c, option);
        }
        Measure::ForGeneric(_) | Measure::ForGenericX | Measure::ForMana => {
            // See CR 701.67a: "you may tap an untapped artifact or creature you control rather
            // than pay that mana." see CR 702.66a: "you may exile a card from your graveyard
            // rather than pay that mana." The cards stay in the graveyard until the last is
            // chosen, then go to exile at once ([`end_substitutes`]).
            let convokes = chosen.measure == Measure::ForMana;
            match option {
                // See CR 702.51a: "you may tap an untapped creature of that color you control
                // rather than pay that mana."
                Some(Opt::Mana { slot, color }) if convokes => {
                    convoke::pay_with(
                        s,
                        t,
                        sink,
                        &mut c,
                        slot,
                        Some(convoke::Symbol::Color(color.index())),
                    )?;
                    paying.left -= 1;
                }
                Some(Opt::ConvokeHybrid { slot, pair }) if convokes => {
                    convoke::pay_with(
                        s,
                        t,
                        sink,
                        &mut c,
                        slot,
                        Some(convoke::Symbol::Hybrid(pair)),
                    )?;
                    paying.left -= 1;
                }
                Some(Opt::Object(slot)) if convokes => {
                    convoke::pay_with(s, t, sink, &mut c, slot, None)?;
                    paying.left -= 1;
                }
                Some(Opt::Mana { slot, color }) => {
                    if let Some(permanent) = s.permanent_at(slot) {
                        mana::activate(s, t, sink, permanent, color)?;
                    }
                }
                Some(Opt::Object(slot)) => {
                    if action == CostAction::Exile {
                        remember_cost_pick(s.graveyard(c.player), &mut paying, slot);
                    } else {
                        let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
                        pay_with(s, t, sink, action, slot)?;
                    }
                    c.substituted += 1;
                    paying.left -= 1;
                }
                _ => {
                    c.step = CastStep::Objects(paying);
                    return end_substitutes(s, t, sink, c);
                }
            }
            c.step = CastStep::Objects(paying);
            crate::continuous::layers::refresh(s, t, sink)?;
            if substitute_options(s, t, &c)?.is_empty() {
                return end_substitutes(s, t, sink, c);
            }
            s.ask(Pending::Casting(c));
            return Ok(());
        }
        Measure::TotalPower(_) => {
            let slot = object.expect("an object to pay with");
            paying.left = pay_with_power(s, t, sink, action, slot, paying.left)?;
        }
        Measure::AtLeast(_) => {
            let picked = object.or(match option {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            });
            return pay_at_least(s, t, sink, c, picked);
        }
        Measure::Count(_) | Measure::UpTo(_) | Measure::ExactlyX => {
            // CR 601.2h: "The player pays the total cost." The cards stay where they are
            // until the last is chosen, then move at once ([`pay_with_all`]).
            let slot = object.expect("an object to pay with");
            let materials = materials::is_materials(part_at(t, top(s), paying.part));
            if chosen.zone == Zone::Graveyard && s.object(slot).zone() == Zone::Graveyard {
                remember_cost_pick(s.graveyard(c.player), &mut paying, slot);
            } else {
                let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
                paying.chosen.insert(slot);
            }
            paying.left -= 1;
            if paying.left == 0 && materials {
                let source = top(s).object().expect("a craft ability's source");
                materials::pay(s, t, sink, c.player, source, paying.chosen)?;
                paying.chosen = Bitboard::EMPTY;
            } else if paying.left == 0 {
                let part = part_at(t, top(s), paying.part);
                if keeps_paid(t, top(s), action, part) {
                    record_paid(s, t, sink, action, paying.chosen)?;
                }
                pay_with_all(s, t, sink, action, chosen, c.player, paying.chosen)?;
                paying.chosen = Bitboard::EMPTY;
            }
        }
    }
    if paying.left == 0 && !matches!(chosen.measure, Measure::ForGeneric(_)) {
        return pay(s, t, sink, c, paying.part + 1);
    }
    c.step = CastStep::Objects(paying);
    s.ask(Pending::Casting(c));
    Ok(())
}

/// Applies an answer to a part paid with one or more permanents, as many as its player likes
/// ([`Measure::AtLeast`]): `picked` joins those chosen, and with no pick, or nothing left to
/// pick, all of them pay the part at once ([CR 601.2h]): "The player pays the total cost." An
/// effect that counts them reads the number as the X of the ability's entry, which has no other
/// ([`keeps_paid`]).
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[cold]
#[inline(never)]
fn pay_at_least<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    picked: Option<L::Slot>,
) -> Result<(), Full> {
    let (action, chosen) = part_being_paid(t, top(s), &c);
    let mut paying = step(&c);
    if let Some(slot) = picked {
        let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
        paying.chosen.insert(slot);
        paying.left = paying.left.saturating_sub(1);
        c.step = CastStep::Objects(paying);
        if paying.left > 0 || !choices(s, t, top(s), &c)?.is_empty() {
            s.ask(Pending::Casting(c));
            return Ok(());
        }
    }
    let part = part_at(t, top(s), paying.part);
    if keeps_paid(t, top(s), action, part) {
        let count = L::Count::try_from_u64(paying.chosen.count().into()).ok_or(Full::here())?;
        s.announce_x(count);
    }
    pay_with_all(s, t, sink, action, chosen, c.player, paying.chosen)?;
    pay(s, t, sink, c, paying.part + 1)
}
