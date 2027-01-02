//! Applies each answer to a part of a cost paid with objects: the object picked pays at once, or
//! joins those that pay together once the last is picked.
//!
//! Implements: none. Pays the parts the parent module declares.

use super::decision::{choices, end_substitutes, pay_with};
use super::eligibility::candidates;
use super::paid::{
    discarded_mana_value, keeps_paid, reads_total_power, record_paid, sacrificed_power,
};
use super::{
    Bitboard, Capability, CastStep, Casting, Chosen, CostAction, Full, GameTable, Layout, Measure,
    Opt, Pending, Sink, StackEntry, State, Zone, among, convoke, mana, materials, part_at,
    part_being_paid, pay, pay_with_all, remember_cost_pick, step, substitute_options, top, totals,
};
use crate::layout::Queue as _;
use crate::state::{LinkKind, Memo};
use vellum_kernel::Number as _;

/// Peels one token off a shared stack when adding `slot` to `paying.chosen` so the remaining
/// tokens in the stack stay available to pay the cost.
fn pick_object<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    paying: &mut crate::state::PayingObjects<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    let one = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    paying.chosen.insert(one);
    Ok(())
}

/// Applies an answer to [`CastStep::Objects`] for a part paid with objects.
pub(super) fn pay_with_object<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let (action, chosen) = part_being_paid(s, t, top(s), &c);
    if let Some(taken) = among::removes(action) {
        return among::perform(s, t, sink, c, taken, option, object);
    }
    let mut paying = step(&c);
    match chosen.measure {
        Measure::All => unreachable!("every one is taken without a choice"),
        Measure::CardTypes(_) | Measure::TotalManaValue(_) | Measure::ManaSymbols(..) => {
            return totals::perform(s, t, sink, c, option);
        }
        Measure::TotalManaValueX => {
            return super::exact_total::perform(s, t, sink, c, option);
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
            let picked = object.or(match option {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            });
            return super::crew::perform(s, t, sink, c, action, picked);
        }
        Measure::AtLeast(_) => {
            let picked = object.or(match option {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            });
            return pay_at_least(s, t, sink, c, picked);
        }
        Measure::UpTo(_) if action == CostAction::Sacrifice => {
            let picked = object.or(match option {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            });
            return pay_up_to(s, t, sink, c, picked);
        }
        Measure::TargetsManaValue => {
            unreachable!("read as evidence of the X the spell keeps")
        }
        Measure::Count(_)
        | Measure::DifferentNames(_)
        | Measure::SameName(_)
        | Measure::SharedColor(_)
        | Measure::SharedCardType(_)
        | Measure::SharedCreatureType(_)
        | Measure::UpTo(_)
        | Measure::ExactlyX
        | Measure::HalfUp
        | Measure::CountOf(_)
        | Measure::EachOf(_) => {
            // CR 601.2h: "The player pays the total cost." The cards stay where they are
            // until the last is chosen, then move at once ([`pay_with_all`]).
            let slot = object.expect("an object to pay with");
            let materials = materials::is_materials(part_at(s, t, top(s), paying.part));
            if chosen.zone == Zone::Graveyard && s.object(slot).zone() == Zone::Graveyard {
                remember_cost_pick(s.graveyard(c.player), &mut paying, slot);
            } else {
                // Peel one token off a shared stack so the rest remain available to pay the cost.
                pick_object(s, sink, &mut paying, slot)?;
            }
            paying.left -= 1;
            if paying.left == 0 && materials {
                let source = top(s).object().expect("a craft ability's source");
                materials::pay(s, t, sink, c.player, source, paying.chosen)?;
                paying.chosen = Bitboard::EMPTY;
            } else if paying.left == 0 {
                let part = part_at(s, t, top(s), paying.part);
                let keeps = keeps_paid(t, top(s), action, part);
                // A card exiled from a hand is a new object in exile, which is the one the effect
                // names (see CR 400.7), so it is recorded once it is there. An activated ability
                // that reads `Objects::ExiledForThisCost` also records graveyard-exiled cards
                // once they arrive in exile, while spells that read a card's graveyard
                // characteristics keep their pre-move graveyard snapshot.
                let recorded_in_exile = keeps
                    && action == CostAction::Exile
                    && (chosen.zone == Zone::Hand
                        || (chosen.zone == Zone::Battlefield
                            && (top(s).ability_in(t))
                                .is_some_and(vellum_card::Ability::permits_paid))
                        || (chosen.zone == Zone::Graveyard
                            && (top(s).ability_in(t))
                                .is_some_and(vellum_card::Ability::reads_each_paid)));
                if keeps && chosen.measure == Measure::ExactlyX {
                    // X has done its work for cards discarded: their total mana value takes its
                    // place, as the powers do of creatures sacrificed ([`pay_at_least`]). Other
                    // costs leave X for the effect, as "return X Swamps" does: a spell keeps what
                    // it returned even where nothing reads it.
                    if action == CostAction::Discard {
                        let total = discarded_mana_value(s, t, paying.chosen);
                        s.announce_x(L::Count::try_from_u64(total).ok_or(Full::here())?);
                    }
                } else if keeps
                    && !recorded_in_exile
                    // Recorded once a pick of a face-down pile is a card of it (`process`).
                    && action != CostAction::PutExiledWithThis
                {
                    record_paid(s, t, sink, action, paying.chosen)?;
                }
                // "Sacrifice a creature" may sacrifice the ability's own source.
                if matches!(
                    action,
                    CostAction::Sacrifice
                        | CostAction::ReturnToHand
                        | CostAction::BeamUp { .. }
                        | CostAction::Exile
                ) && (top(s).object()).is_some_and(|source| paying.chosen.contains(source.slot))
                {
                    super::source::keep_watched_source(s, t, sink)?;
                }
                let moved = paying.chosen;
                pay_with_all(s, t, sink, action, chosen, c.player, moved)?;
                if recorded_in_exile {
                    let exiled = moved.filter(|slot| s.object(slot).zone() == Zone::Exile);
                    record_paid(s, t, sink, action, exiled)?;
                }
                link_paid(s, t, sink, action, moved)?;
                paying.chosen = Bitboard::EMPTY;
                if (action, chosen.zone) == (CostAction::Bottom, Zone::Graveyard)
                    && super::pay_objects::arrange_bottom(s, &mut c, paying.part, moved)
                {
                    return Ok(());
                }
            }
        }
    }
    if paying.left == 0 && !matches!(chosen.measure, Measure::ForGeneric(_)) {
        return after_part(s, t, sink, c, paying.part);
    }
    c.step = CastStep::Objects(paying);
    s.ask(Pending::Casting(c));
    Ok(())
}

/// Applies an answer to a part paid with one or more objects, as many as its player likes, as
/// "sacrifice one or more artifacts", "exile one or more creature cards from your graveyard" and
/// craft's "one or more Dinosaurs" are
/// ([`Measure::AtLeast`]): `picked` joins those chosen, and with no pick, or nothing left to
/// pick, all of them pay the part at once ([CR 601.2h]): "The player pays the total cost." An
/// effect that counts them reads the number as the X of the ability's entry, which has no other
/// ([`keeps_paid`]). A spell's effect that asks for the total power of what it sacrificed reads that
/// there instead ([`sacrificed_power`]).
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
    let what = part_being_paid(s, t, top(s), &c);
    let mut paying = step(&c);
    let part = part_at(s, t, top(s), paying.part);
    if let Some(slot) = picked {
        // Materials come from the battlefield too, so they are taken in no order.
        if what.1.zone == Zone::Graveyard && !materials::is_materials(part) {
            remember_cost_pick(s.graveyard(c.player), &mut paying, slot);
        } else {
            pick_object(s, sink, &mut paying, slot)?;
        }
        paying.left = paying.left.saturating_sub(1);
        c.step = CastStep::Objects(paying);
        if paying.left > 0 || !choices(s, t, top(s), &c)?.is_empty() {
            s.ask(Pending::Casting(c));
            return Ok(());
        }
    }
    if materials::is_materials(part) {
        let source = top(s).object().expect("a craft ability's source");
        materials::pay(s, t, sink, c.player, source, paying.chosen)?;
        return pay(s, t, sink, c, paying.part + 1);
    }
    take_all(s, t, sink, &c, paying.part, what, paying.chosen)?;
    pay(s, t, sink, c, paying.part + 1)
}

/// Applies an answer to a part that sacrifices up to a number of permanents, "Sacrifice up to
/// three permanents" ([`Measure::UpTo`]): `picked` joins those chosen, and with no pick, the
/// number reached or nothing left to pick, all of them, perhaps none, pay the part at once
/// ([CR 601.2h]): "The player pays the total cost." Each is kept for the effect with its last
/// known information ([`record_paid`]).
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[cold]
#[inline(never)]
fn pay_up_to<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    picked: Option<L::Slot>,
) -> Result<(), Full> {
    let (action, chosen) = part_being_paid(s, t, top(s), &c);
    let mut paying = step(&c);
    if let Some(slot) = picked {
        pick_object(s, sink, &mut paying, slot)?;
        paying.left = paying.left.saturating_sub(1);
        c.step = CastStep::Objects(paying);
        if paying.left > 0 && !choices(s, t, top(s), &c)?.is_empty() {
            s.ask(Pending::Casting(c));
            return Ok(());
        }
    }
    record_paid(s, t, sink, action, paying.chosen)?;
    if (top(s).object()).is_some_and(|source| paying.chosen.contains(source.slot)) {
        super::source::keep_watched_source(s, t, sink)?;
    }
    pay_with_all(s, t, sink, action, chosen, c.player, paying.chosen)?;
    note_tapped(s, t, action, paying.chosen)?;
    if (action, chosen.zone) == (CostAction::Bottom, Zone::Graveyard)
        && super::pay_objects::arrange_bottom(s, &mut c, paying.part, paying.chosen)
    {
        return Ok(());
    }
    pay(s, t, sink, c, paying.part + 1)
}

/// Moves on from the cost part at `part` once its objects have been paid (and arranged, if it put
/// cards on the bottom of a library).
pub(super) fn after_part<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    part: u8,
) -> Result<(), Full> {
    if super::escalate::is(part) {
        return super::squad::pay_spell(s, t, sink, c);
    }
    if super::squad::is(part) {
        return pay(s, t, sink, c, 0);
    }
    pay(s, t, sink, c, part + 1)
}

/// Pays the part at `index` of the spell or ability on top of the stack with every object that can
/// pay
/// it, all at once, asking nothing: "sacrifice all creatures you control" (see CR 601.2h). With
/// none, the part is paid with none.
#[cold]
#[inline(never)]
pub(super) fn take_every<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    index: u8,
    (action, chosen): (CostAction, &Chosen),
) -> Result<(), Full> {
    let payer = top(s).object().expect("a spell or an ability of an object");
    let all = candidates(s, t, c.player, payer.slot, action, chosen);
    // "Sacrifice all lands you control", of a land whose own ability it is.
    if action == CostAction::Sacrifice && all.contains(payer.slot) {
        super::source::keep_watched_source(s, t, sink)?;
    }
    take_all(s, t, sink, c, index, (action, chosen), all)
}

/// Pays the part at `index`, which takes any number of objects, with `taken`, all at once. "This
/// creature and any number of other creatures" takes the ability's source with them
/// ([`vellum_card::Cost::sacrifices_this_and_others`]), so each of them sees the others die, and
/// the effect counts it too. Where the effect reads their total power, it may name the cards too
/// ([`vellum_card::Objects::Paid`]), so each that a graveyard then holds remembers the source.
#[cold]
#[inline(never)]
pub(super) fn take_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    index: u8,
    (action, chosen): (CostAction, &Chosen),
    mut taken: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let mut linked = None;
    if takes_source_too(t, top(s))
        && let Some(source) = top(s).object().filter(|&source| s.is_current(source))
    {
        super::source::keep_watched_source(s, t, sink)?;
        taken.insert(source.slot);
        if reads_total_power(t, top(s)) {
            linked = Some((source, s.with_piles(taken)));
        }
    }
    if keeps_paid(t, top(s), action, part_at(s, t, top(s), index)) {
        let kept = if action == CostAction::Sacrifice && reads_total_power(t, top(s)) {
            sacrificed_power(s, t, sink, taken)?
        } else {
            s.each_token(taken).count()
        };
        s.announce_x(L::Count::try_from_u64(kept).ok_or(Full::here())?);
    }
    pay_with_all(s, t, sink, action, chosen, c.player, taken)?;
    if let Some((source, cards)) = linked {
        // A token is no card, and a card that went to another zone is not in a graveyard to find.
        for slot in s
            .unstacked(cards & s.in_zone(Zone::Graveyard))
            .sorted(|slot| slot)
        {
            if !s.object(slot).is_token() {
                s.remember(slot, Memo::linked(LinkKind::SacrificedWith, source))?;
            }
        }
    }
    link_paid(s, t, sink, action, taken)
}

/// Whether the ability `entry` sacrifices its source together with the permanents its player
/// chooses, so that the part that names the source alone has nothing left to pay.
pub(super) fn takes_source_too<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    (entry.ability_in(t)).is_some_and(|ability| ability.cost().sacrifices_this_and_others())
}

/// Notes each of `objects`, which a cost with `action` just took, as tapped to pay for the ability on
/// top of the stack ([`super::note_tapped_to_pay`]). One test of the action for any other cost, and one more in
/// a game with no card that asks.
#[inline]
fn note_tapped<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    action: CostAction,
    objects: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if action == CostAction::Tap && t.can(Capability::ReadsTappedToPay) {
        for slot in objects.one_per_stack().sorted(|slot| slot) {
            super::note_tapped_to_pay(s, t, slot)?;
        }
    }
    Ok(())
}

/// Links the objects that a cost of the spell on top of the stack has just exiled to that spell,
/// as [`link_exiled`](super::super::delve::link_exiled) does those delve exiles: "As an additional
/// cost to cast this spell, exile a creature you control", and then "each card exiled with it"
/// (see CR 607.2q). Not the cards of a cost that something else asks for, as a permission to cast the
/// spell from a graveyard does: the abilities that rule links are both printed on the spell. One test
/// of the action for any other cost.
#[inline]
pub(super) fn link_paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    objects: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if action == CostAction::Exile && !exiled_for_another(s, t) {
        super::super::delve::link_exiled(s, t, sink, objects)?;
    }
    note_tapped(s, t, action, objects)
}

/// Whether the top of the stack is a spell no cost of whose own face exiles cards that its permanent
/// names as "exiled with" it, so what a cost of it exiled was asked for by something else.
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
fn exiled_for_another<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let entry = top(s);
    entry.spell().is_some() && !t.def(entry.card()).face(entry.face()).links_exiled_cost()
}
