//! The objects a casting's payment asks for: the choices of a part, the decision, paying with
//! a chosen object, and the substitutes that end a payment.

use super::{
    Bitboard, Candidates, CastStep, Casting, CostAction, DELVE_PART, Decision, DecisionKind, Full,
    GameTable, Layout, Measure, PayingObjects, Pending, Prompt, Purpose, Queue, Sink, StackEntry,
    StackItem, State, Zone, candidates_through, choose, collapse, collapse_in_order, convoke,
    event, graveyard_start, itself, keyword_purpose, materials, moving, part_at, part_being_paid,
    pay_mana, pay_with_all, purpose, step, step_count, substitute_options, top, total_by_symbol,
    total_cost, totals, waterbend,
};
use super::{OPTIONS, Opt, mana_before_parts, tap_beside_mana};
use crate::card::Chosen;
use crate::casting::costs::spent_by_entry;
use crate::ids::Seat;
use crate::mana;
use crate::state::CastKind;
use vellum_kernel::UnsignedNumber as _;

/// The objects the step may choose next, one of each set of interchangeable ones (§7.2).
/// From a graveyard: the cards from position `graveyard_from` up that leave enough above
/// them for the `left - 1` still to choose after, the lowest of interchangeable ones, which
/// leaves every choice the others would. So every set of cards is one sequence of answers,
/// and a graveyard with no more cards than the cost takes asks nothing.
pub(super) fn choices<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Result<Bitboard<L::Slot>, Full> {
    let (action, chosen) = part_being_paid(s, t, entry, c);
    let paying = step(c);
    let PayingObjects {
        chosen: picked,
        left,
        ..
    } = paying;
    if materials::is_materials(part_at(s, t, entry, paying.part)) {
        let words = s.entry_words(entry);
        let able = materials::candidates(s, t, c.player, itself(entry), chosen, words);
        let able = if let Measure::EachOf(kinds) = chosen.measure {
            let kinds = materials::Kinds::of(s, t, c.player, itself(entry), chosen, kinds, words);
            kinds.leaving_the_rest(s, picked, able & !picked)
        } else if let Measure::SharedCardType(_) = chosen.measure {
            super::shared_card_type::next(s, t, able & !picked, picked, left)
        } else {
            able & !picked
        };
        return Ok(collapse(s, able));
    }
    if let Some(objects) = choose::objects(part_at(s, t, entry, paying.part)) {
        let words = s.entry_words(entry);
        let able = choose::candidates(s, t, c.player, itself(entry), objects, words);
        return Ok(collapse(s, able & !picked));
    }
    let mut able = candidates_through(
        s,
        t,
        c.player,
        itself(entry),
        action,
        chosen,
        s.entry_words(entry),
    ) & !picked;
    if let Measure::TotalPower(_) = chosen.measure {
        able = super::crew::crewers(s, t, entry.ability_in(t), able);
    }
    // A permanent that the same cost sacrifices or returns to a hand can't also be sacrificed
    // for a chosen part of it ([`super::beside_source`]).
    if action == CostAction::Sacrifice
        && c.kind == CastKind::Activation
        && entry.ability_in(t).is_some_and(|ability| {
            ability.cost().does(CostAction::ReturnToHand)
                || ability.cost().does(CostAction::Sacrifice)
        })
    {
        able.remove(itself(entry));
    }
    // Every permanent with a counter is offered: two that are alike stop being so once one has
    // given a counter, and the same one may give the next too.
    if let Some(taken) = super::among::removes(action) {
        if taken.from_one {
            able = super::among::giving(s, t, able, left);
        }
        return Ok(able);
    }
    if action == CostAction::ExileFromOneGraveyard {
        let able = super::one_graveyard::next(s, able, picked, left);
        return Ok(collapse(s, able));
    }
    if let Measure::DifferentNames(_) = chosen.measure {
        let able = super::different_names::next(s, t, able, picked, left);
        return Ok(collapse(s, able));
    }
    if let Measure::SameName(_) = chosen.measure {
        let able = super::same_name::next(s, t, able, picked);
        return Ok(collapse(s, able));
    }
    if let Measure::SharedColor(_) = chosen.measure {
        let able = super::shared_color::next(s, t, able, picked, left);
        return Ok(collapse(s, able));
    }
    if let Measure::SharedCreatureType(_) = chosen.measure {
        let offered = super::shared_type::next(s, t, able, picked);
        let offered = if action == CostAction::Tap && c.kind == CastKind::Activation {
            let mates = |slot| super::shared_type::mates(s, t, able, slot);
            leaving_mana(s, t, entry, c, &mates, offered)?
        } else {
            offered
        };
        return Ok(collapse(s, offered));
    }
    if let Measure::EachOf(kinds) = chosen.measure {
        let (player, itself, words) = (c.player, itself(entry), s.entry_words(entry));
        // The source that the same cost sacrifices stands for none of the kinds.
        let parts = entry.ability_in(t).map_or(&[][..], |a| a.cost().parts());
        let chosen = &super::beside_source(action, chosen, parts);
        let kinds =
            materials::Kinds::of_permanents(s, t, player, itself, action, chosen, kinds, words);
        return Ok(collapse(s, kinds.leaving_the_rest(s, picked, able)));
    }
    let completable = if super::escalate::is(paying.part) {
        super::escalate::completable(s, t, &paying, able)?
    } else if super::squad::is(paying.part) {
        super::squad::completable(s, t, c, &paying, able)?
    } else {
        moving::completable_choices(s, t, entry, c.player, &paying, able)?
    };
    let completable = if action == CostAction::Tap
        && c.kind == CastKind::Activation
        && let Measure::Count(_) | Measure::ExactlyX = chosen.measure
    {
        let others = |slot| {
            let mut rest = able;
            rest.remove(slot);
            rest
        };
        leaving_mana(s, t, entry, c, &others, completable)?
    } else {
        completable
    };
    if matches!(action, CostAction::Process | CostAction::PutExiledWithThis) {
        return super::process::offered(s, t, c.player, completable, left);
    }
    Ok(match (chosen.measure, chosen.zone) {
        (Measure::Count(_) | Measure::ExactlyX | Measure::CountOf(_), Zone::Graveyard)
            if !action.takes_from_any_graveyard() =>
        {
            let graveyard = s.graveyard(c.player);
            let last = graveyard
                .iter()
                .enumerate()
                .rev()
                .filter(|&(_, &slot)| able.contains(slot))
                .nth(usize::from(left) - 1)
                .expect("enough cards to pay the cost")
                .0;
            collapse_in_order(
                s,
                graveyard[graveyard_start(graveyard, &paying)..=last]
                    .iter()
                    .copied()
                    .filter(|&slot| completable.contains(slot)),
            )
        }
        (Measure::AtLeast(_), Zone::Graveyard) => {
            next_of_any_number(s, c.player, &paying, able, completable)
        }
        _ => collapse(s, completable),
    })
}

/// The cards of `completable` that a part taking "one or more" cards of `player`'s graveyard may
/// take next. As with a number of cards, they are taken from the bottom up, so that every set of
/// cards is one sequence of answers, and each leaves enough of `able` above it for the least the
/// part still takes. None once no card is left above the last one taken.
#[cold]
#[inline(never)]
fn next_of_any_number<L: Layout>(
    s: &State<L>,
    player: Seat,
    paying: &PayingObjects<L>,
    able: Bitboard<L::Slot>,
    completable: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let graveyard = s.graveyard(player);
    let above = &graveyard[graveyard_start(graveyard, paying)..];
    let still = usize::from(paying.left.saturating_sub(1));
    let last = (above.iter().enumerate().rev())
        .filter(|&(_, &slot)| able.contains(slot))
        .nth(still);
    let Some((last, _)) = last else {
        return Bitboard::EMPTY;
    };
    let offered = above[..=last].iter().copied();
    collapse_in_order(s, offered.filter(|&slot| completable.contains(slot)))
}

/// The picks of `offered` after which the activation's mana can still be paid, where its
/// parts are paid before its mana: the picked permanents, and enough of the `others` that may be
/// picked after each for the rest of the part, are kept from tapping for it.
fn leaving_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    others: &dyn Fn(L::Slot) -> Bitboard<L::Slot>,
    offered: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let cost = total_cost(s, t, entry, c)?;
    if cost.is_zero() || mana_before_parts(s, t) {
        return Ok(offered);
    }
    let PayingObjects {
        chosen: picked,
        left,
        ..
    } = step(c);
    let mut kept = spent_by_entry(s, t, entry);
    kept |= picked;
    let paying = mana::Paying::of_cast(s, t, entry, c);
    let full = std::cell::Cell::new(None);
    let pays = |s: &State<L>, exclude| {
        mana::payable(s, t, c.player, cost, exclude, paying).unwrap_or_else(|error| {
            full.set(Some(error));
            false
        })
    };
    let result = offered.filter(|slot| {
        let mut kept = kept;
        kept.insert(slot);
        tap_beside_mana(s, others(slot), u16::from(left) - 1, kept, &pays).unwrap_or_else(|error| {
            full.set(Some(error));
            false
        })
    });
    full.get().map_or(Ok(result), Err)
}

/// The question that is about the spell as a whole and not about an object that pays a cost: which
/// opponent gains life, or which sticker the spell gets (see CR 601.2b).
fn about_the_spell<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<Result<Decision<L>, Full>> {
    if super::opponent::gains(s, t, entry, c).is_some() {
        return Some(super::opponent::decision(s, t, c));
    }
    super::sticker_kicker::asks(s, t, entry, c).then(|| super::sticker_kicker::decision(s, t, c))
}

/// The question of [`CastStep::Objects`].
pub(in crate::casting) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    if let Some(question) = about_the_spell(s, t, entry, c) {
        return question;
    }
    if super::removal::paying(s, t, entry, c) {
        return super::removal::decision(s, c);
    }
    if let Some(beheld) = super::behold::being_beheld(s, t, entry, c) {
        return super::behold::decision(s, t, c, &beheld);
    }
    let (action, chosen) = part_being_paid(s, t, entry, c);
    if super::among::removes(action).is_some()
        && let Some(question) = super::among::kind_question(s, c, action)?
    {
        return Ok(question);
    }
    // Craft's materials are never the craft permanent, which its cost exiles first: "exile".
    // Only a tap of creatures by power or of one creature can be saddle's or station's. A
    // spell's tap of a number of creatures, conspire's, is asked as harmonize's tap is.
    let purpose = if materials::is_materials(part_at(s, t, entry, step(c).part)) {
        Purpose::ExileCost
    } else if action == CostAction::Tap
        && entry.spell().is_some()
        && matches!(chosen.measure, Measure::Count(_))
    {
        Purpose::TapCost
    } else if action == CostAction::Tap
        && matches!(chosen.measure, Measure::TotalPower(_) | Measure::Count(1))
    {
        keyword_purpose(t, entry).unwrap_or_else(|| purpose(action, chosen))
    } else if chosen.measure == Measure::ForMana && entry.spell().is_none() {
        // An ability's own words let creatures pay for it. That is not convoke, so it is
        // asked as the other costs paid by tapping are, with the mana left to pay.
        Purpose::Waterbend
    } else {
        purpose(action, chosen)
    };
    let prompt = if action == CostAction::PutOnTop {
        Prompt::new(purpose).places(crate::card::Place::Top, crate::card::Place::None)
    } else if action == CostAction::Bottom {
        Prompt::new(purpose).places(crate::card::Place::Bottom, crate::card::Place::None)
    } else {
        Prompt::new(purpose)
    };
    let left = step(c).left;
    let (kind, candidates, prompt) = match chosen.measure {
        // Delve's cards, picked one at a time up to the generic mana left, with an end once
        // mana can pay the rest: Arena's chooser of graveyard cards, "Submit 2".
        Measure::ForGeneric(_) if action == CostAction::Exile => {
            let mut least = 0;
            let options = super::substitutes::options(s, t, c, Some(&mut least))?;
            (
                DecisionKind::ChooseUpTo,
                Candidates::Options(options),
                prompt.count(u16::from(least)).most(u16::from(left)),
            )
        }
        // Each object pays one generic mana, or for convoke one mana of its color, or the
        // rest is paid with mana.
        Measure::ForGeneric(_) | Measure::ForGenericX | Measure::ForMana => (
            DecisionKind::ManaPayment,
            Candidates::Options(substitute_options(s, t, c)?),
            prompt.cost(total_cost(s, t, entry, c)?.prompt_cost()),
        ),
        // The total the part asks for, and what of it is still to pay.
        Measure::TotalPower(n) => {
            let (kind, able) = super::crew::question(choices(s, t, entry, c)?, left)?;
            let prompt = prompt.count(u16::from(n)).most(u16::from(left));
            (kind, able, prompt)
        }
        // "Tap {X} untapped artifacts you control.", with a Submit that counts.
        Measure::ExactlyX if action == CostAction::Tap => (
            DecisionKind::ChooseObject,
            Candidates::Objects(choices(s, t, entry, c)?),
            prompt
                .count(u16::from(step_count(entry.x.to_u64())?))
                .most(u16::from(left)),
        ),
        // "Sacrifice one or more artifacts", "Exile one or more creature cards from your
        // graveyard": once the least is picked, the player may end, and the end comes first, so
        // that a rollout gives up no more than it must.
        Measure::AtLeast(_) => {
            let able = choices(s, t, entry, c)?;
            let most = left_to_pick(s, t, entry, c, action, chosen);
            let prompt = prompt.most(most);
            if left > 0 {
                (
                    DecisionKind::ChooseObject,
                    Candidates::Objects(able),
                    prompt,
                )
            } else {
                let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
                options.push(Opt::Done)?;
                Candidates::<L>::extend_options(&mut options, able, |out, slot| {
                    out.push(Opt::Object(slot))
                })?;
                (
                    DecisionKind::ChooseUpTo,
                    Candidates::Options(options),
                    prompt,
                )
            }
        }
        // "Sacrifice up to three permanents": the player may end at any pick, and `left` more
        // may be picked.
        Measure::UpTo(_) if action == CostAction::Sacrifice => {
            let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
            options.push(Opt::Done)?;
            Candidates::<L>::extend_options(
                &mut options,
                choices(s, t, entry, c)?,
                |out, slot| out.push(Opt::Object(slot)),
            )?;
            (
                DecisionKind::ChooseUpTo,
                Candidates::Options(options),
                prompt.most(u16::from(left)),
            )
        }
        // "Remove three counters from an artifact or creature you control": one pick, and the count.
        Measure::ExactlyX if action == CostAction::RemoveCountersFromOne => (
            DecisionKind::ChooseObject,
            Candidates::Objects(choices(s, t, entry, c)?),
            prompt.count(u16::from(left)).most(1),
        ),
        // Blight's prompt carries how many counters the creature gets. The X cards an ability
        // exiles from a graveyard are asked for as any number of them is.
        Measure::Count(_)
        | Measure::DifferentNames(_)
        | Measure::SameName(_)
        | Measure::SharedColor(_)
        | Measure::SharedCardType(_)
        | Measure::SharedCreatureType(_)
        | Measure::ExactlyX
        | Measure::HalfUp
        | Measure::CountOf(_)
        | Measure::UpTo(_)
        | Measure::EachOf(_) => (
            DecisionKind::ChooseObject,
            Candidates::Objects(choices(s, t, entry, c)?),
            if let CostAction::PutCounters(_, n) = action {
                prompt.count(u16::from(n))
            } else {
                prompt
            }
            .most(u16::from(left)),
        ),
        Measure::TargetsManaValue => {
            unreachable!("read as evidence of the X the spell keeps")
        }
        Measure::All => unreachable!("every one is taken without a choice"),
        // The total the part asks for, and how many objects there are to pick from.
        Measure::TotalManaValueX => (
            DecisionKind::ChooseUpTo,
            Candidates::Options(super::exact_total::answers(s, t, c)?),
            prompt
                .count(u16::from(step_count(entry.x.to_u64())?))
                .most(left_to_pick(s, t, entry, c, action, chosen)),
        ),
        Measure::CardTypes(n) | Measure::TotalManaValue(n) | Measure::ManaSymbols(n, _) => (
            DecisionKind::ChooseUpTo,
            Candidates::Options(totals::answers(s, t, c)?),
            prompt.count(u16::from(n)).most(u16::from(left)),
        ),
    };
    Ok(Decision {
        player: c.player,
        decider: c.player,
        kind,
        candidates,
        prompt,
        about: Bitboard::EMPTY,
        filter: None,
    })
}

/// Does the part's action to the object chosen for it.
pub(super) fn pay_with<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    slot: L::Slot,
) -> Result<(), Full> {
    match action {
        CostAction::Tap => match s.permanent_at(slot) {
            Some(permanent) => {
                event::tap_together(s, t, sink, permanent)?;
                super::note_tapped_to_pay(s, t, slot)
            }
            None => Ok(()),
        },
        CostAction::Untap
        | CostAction::Sacrifice
        | CostAction::Discard
        | CostAction::Exile
        | CostAction::ExileAny
        | CostAction::ExileFromOneGraveyard
        | CostAction::Reveal
        | CostAction::RevealChoice
        | CostAction::RevealChosenOpponent
        | CostAction::RemoveCounter(_)
        | CostAction::RemoveCounters(..)
        | CostAction::RemoveCountersFromOne
        | CostAction::PutCounters(..)
        | CostAction::PutXCounters(_)
        | CostAction::Choose
        | CostAction::Exert
        | CostAction::Unattach
        | CostAction::Process
        | CostAction::PutExiledWithThis
        | CostAction::Bottom
        | CostAction::PutOnTop
        | CostAction::BeamUp { .. }
        | CostAction::ReturnToHand => {
            unreachable!("the card table refuses a cost the engine cannot pay")
        }
    }
}

/// Ends paying generic mana with objects: the cards chosen to exile go at once, and the rest
/// of the cost is paid with mana.
pub(super) fn end_substitutes<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
    let mut paying = step(&c);
    if !paying.chosen.is_empty() {
        let (action, chosen) = part_being_paid(s, t, top(s), &c);
        pay_with_all(s, t, sink, action, chosen, c.player, paying.chosen)?;
        if paying.part == DELVE_PART {
            super::super::delve::link_delved(s, t, sink, paying.chosen)?;
            super::super::delve::remember_keywords(s, t, paying.chosen)?;
        }
        paying.chosen = Bitboard::EMPTY;
        c.step = CastStep::Objects(paying);
    }
    crate::continuous::layers::refresh(s, t, sink)?;
    if paying.part == DELVE_PART {
        return after_delve(s, t, sink, c);
    }
    if paying.part == waterbend::PART {
        return after_waterbend(s, t, sink, c);
    }
    pay_mana(s, t, sink, c)
}

/// After delve, waterbending and then convoke can pay the remaining mana symbols
/// (see CR 702.51a).
pub(super) fn after_delve<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
) -> Result<(), Full> {
    next_substitute(s, t, sink, c)
}

/// Turns to the next way a spell's caster may pay its mana with objects: waterbending, for a
/// waterbend cost of its own or of the permission it is cast by (see CR 701.67a), then its own convoke or improvise, and
/// then the mana itself.
pub(super) fn next_substitute<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
    let most = waterbend::most(s, t, top(s));
    if most > 0 {
        let cost = total_by_symbol(s, t, top(s), &c, 0)?;
        let left = step_count(convoke::payable_count(waterbend::PART, cost))?.min(most);
        c.step = CastStep::Objects(PayingObjects::start(waterbend::PART, left));
        if left > 0 && !substitute_options(s, t, &c)?.is_empty() {
            s.ask(Pending::Casting(c));
            return Ok(());
        }
    }
    after_waterbend(s, t, sink, c)
}

/// After the waterbending, a spell's own convoke or improvise can pay the rest.
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
fn after_waterbend<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
    // A cost printed on the card says so once the spell is paid for (`waterbent`).
    if top(s)
        .spell()
        .is_some_and(|spell| s.cost_waterbend(spell) > 0)
    {
        waterbend::bent(s, t, c.player)?;
    }
    let entry = top(s);
    if let StackItem::Spell {
        object, card, face, ..
    } = entry.item
        && let Some(part) = convoke::part_of(s, t, c.player, object.slot, t.def(card).face(face))
    {
        let cost = total_by_symbol(s, t, entry, &c, 0)?;
        let left = step_count(convoke::payable_count(part, cost))?;
        c.step = CastStep::Objects(PayingObjects::start(part, left));
        if left > 0 && !substitute_options(s, t, &c)?.is_empty() {
            s.ask(Pending::Casting(c));
            return Ok(());
        }
    }
    pay_mana(s, t, sink, c)
}

/// How many objects may still be picked for the part of a cost that takes "one or more", though
/// [`choices`] offers one of each set of interchangeable ones. Craft's materials come from the
/// graveyard too (see CR 702.167a). Of a graveyard's cards only those above the last one picked
/// are left ([`next_of_any_number`]).
fn left_to_pick<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    action: CostAction,
    chosen: &Chosen,
) -> u16 {
    let words = s.entry_words(entry);
    let mut every = if materials::is_materials(part_at(s, t, entry, step(c).part)) {
        materials::candidates(s, t, c.player, itself(entry), chosen, words)
    } else {
        let mut able = candidates_through(s, t, c.player, itself(entry), action, chosen, words);
        if chosen.zone == Zone::Graveyard {
            let graveyard = s.graveyard(c.player);
            let above = &graveyard[graveyard_start(graveyard, &step(c))..];
            able &= above.iter().copied().collect();
        }
        able
    };
    every &= !step(c).chosen;
    u16::try_from(s.each_token(every).count()).unwrap_or(u16::MAX)
}
