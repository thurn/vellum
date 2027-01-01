//! Options for paying the mana cost with objects.
//!
//! Implements: none. Builds the decisions for the costs that `parts` pays.

use vellum_kernel::Number as _;
use vellum_kernel::layout::PaymentCost;

use super::super::costs::spent_by_entry;
use super::super::for_objects::ForObjects;
use super::super::mana_payment::PermanentCost;
use super::super::{delve, outlets};

use super::{
    ActivationPayment, Bitboard, Candidates, Capability, Casting, Chosen, CostAction, CostPart,
    DELVE_PART, Full, Funds, GameTable, Layout, Measure, OPTIONS, Opt, Queue, StackEntry, State,
    Zone, candidates_through, collapse, collapse_in_order, convoke, graveyard_start, itself, mana,
    part_being_paid, pay_with, step, top, total_cost, waterbend,
};

/// The part of an ability's cost paid rather than mana, with its place among the
/// parts and the most mana it pays: a number the part says ([`Measure::ForGeneric`]), the
/// ability's X, `x` ([`Measure::ForGenericX`]), or all of it ([`Measure::ForMana`]). A card table
/// holds no cost with two.
pub(in crate::casting) fn substitute(
    parts: &'static [CostPart],
    x: u64,
) -> Option<(u8, CostAction, &'static Chosen, u8)> {
    parts.iter().zip(0..).find_map(|(part, index)| match part {
        CostPart::Chosen(action, chosen) => match chosen.measure {
            Measure::ForGeneric(n) => Some((index, *action, chosen, n)),
            // Any number of creatures, up to the mana of the cost.
            Measure::ForMana => Some((index, *action, chosen, u8::MAX)),
            // More permanents than a byte counts pay the rest with mana.
            Measure::ForGenericX => {
                Some((index, *action, chosen, u8::try_from(x).unwrap_or(u8::MAX)))
            }
            Measure::Count(_)
            | Measure::TotalPower(_)
            | Measure::CardTypes(_)
            | Measure::TotalManaValue(_)
            | Measure::ManaSymbols(..)
            | Measure::TotalManaValueX
            | Measure::AtLeast(_)
            | Measure::DifferentNames(_)
            | Measure::SameName(_)
            | Measure::SharedColor(_)
            | Measure::SharedCardType(_)
            | Measure::SharedCreatureType(_)
            | Measure::EachOf(_)
            | Measure::UpTo(_)
            | Measure::All
            | Measure::HalfUp
            | Measure::ExactlyX
            | Measure::CountOf(_)
            | Measure::TargetsManaValue => None,
        },
        CostPart::This(_)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForEach(..)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::PayCounters(..)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::StickerKicker
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::ExileTopOfGraveyard { .. }
        | CostPart::Choose(_)
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. }
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::RollDie(_)
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::OpponentGainsLife(_)
        | CostPart::EachOtherPlayerGainsLife(_)
        | CostPart::TargetOpponentDraws(_)
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_) => None,
    })
}

/// The answers while paying generic mana with objects (see CR 701.67a): tap one more, while the
/// rest stays payable, or pay what is left with mana, when it can be. Interchangeable ones
/// are one answer (§7.2). The human can also activate a mana ability
/// ([CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g)): "the player then has a
/// chance to activate mana abilities". Empty when there is no choice to make.
pub(super) fn substitute_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    options(s, t, c, None)
}

/// When opening the delve chooser, also give it the least number of cards that
/// leaves a payable cost. Checking for a next step needs only the options.
pub(super) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    delve_minimum: Option<&mut u8>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let entry = top(s);
    let cost = total_cost(s, t, entry, c)?;
    let activation = ActivationPayment::of_entry(s, t, entry, cost, c);
    let paying_objects = step(c);
    let left = paying_objects.left;
    let delving = paying_objects.part == DELVE_PART;
    let no_mana = super::forbids_mana(t, entry);
    let (action, chosen) = part_being_paid(s, t, entry, c);
    let by_symbol = ForObjects::of_entry(s, t, entry, c, cost, None)?;
    if chosen.measure == Measure::ForMana {
        return convoke::options(s, t, c, entry, by_symbol);
    }
    let funds = if no_mana || left == 0 {
        None
    } else {
        Some(Funds::of(s, t, c.player)?)
    };
    let objects = if left > 0 {
        object_options(s, t, c, by_symbol, funds.as_ref(), activation.as_ref())?
    } else {
        Default::default()
    };
    // Delve chooses cards before making mana. With only generic symbols, tapping a source
    // for mana preserves at least as much payment as leaving it untapped.
    let may_activate = !no_mana
        && action == CostAction::Tap
        && s.profile().taps_mana.contains(c.player)
        && c.substituted == 0;
    let manual_mana =
        may_activate && cost.symbols.iter().all(|&n| n.is_zero()) && !cost.has_colored_symbols();
    if objects.is_empty() && !manual_mana {
        return Ok(out);
    }
    let can_end = if delving {
        delving_can_end(s, t, c, entry, funds.as_ref(), by_symbol, delve_minimum)
    } else if paying_objects.part == waterbend::PART {
        waterbent_rest_pays(
            s,
            t,
            c,
            entry,
            funds.as_ref(),
            (by_symbol, 0, super::kept::reserved_by(s, t, entry)),
        )
    } else if no_mana {
        cost.is_zero()
    } else {
        substitute_mana_payable(s, t, c, entry, cost, activation.as_ref())?
    };
    if can_end {
        out.push(Opt::Done)?;
    }
    for &o in objects.iter() {
        out.push(o)?;
    }
    // Append the mana choices so existing candidate indices hold.
    if manual_mana {
        mana::waterbend_mana_options(s, t, c.player, &mut out);
    } else if may_activate && !objects.is_empty() && convoke::improvises(action, chosen) {
        convoke::improvise_mana(s, t, c, by_symbol, &objects, &mut out)?;
    }
    if out.as_slice() == [Opt::Done] {
        return Ok(Default::default());
    }
    Ok(out)
}

/// Whether the player may stop picking cards for delve, as mana can pay `cost`, what is left. Where
/// it can't, `minimum` becomes the least number of cards that leave a payable cost.
fn delving_can_end<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    funds: Option<&Funds<L>>,
    cost: ForObjects<L>,
    minimum: Option<&mut u8>,
) -> bool {
    let picking = step(c);
    let graveyard = s.graveyard(c.player);
    let from = graveyard_start(graveyard, &picking);
    let able = delve::delve_candidates(s, t, c.player, itself(entry)) & !picking.chosen;
    let later = (graveyard.get(from..).unwrap_or_default().iter().copied())
        .filter(|&slot| able.contains(slot))
        .collect();
    let split = delve::Split {
        cards: able,
        picked: picking.chosen,
        later,
        most: 0,
        room: delving_room(s, t, c, entry),
    };
    let pays = |most| {
        let split = delve::Split { most, ..split };
        delve::picks_pay(s, t, c, entry, funds, cost, split)
    };
    let done = pays(0);
    if !done && let Some(minimum) = minimum {
        // Each additional card pays one more generic mana (see CR 702.66a).
        // A legal first pick guarantees a way to pay with at most `left` cards.
        let mut low = 1u8;
        let mut high = picking.left;
        while low < high {
            let mid = low.midpoint(high);
            if pays(mid) {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        *minimum = low;
    }
    done
}

/// How many more cards of the graveyard delve and the mana abilities that take such cards may take
/// together ([`delve::Split::room`]). Those picked for delve are still there.
fn delving_room<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> u8 {
    if !t.can(Capability::CardOutlet) {
        return u8::MAX;
    }
    let picked = s.unstacked(step(c).chosen).count();
    let most = delve::entry_most(s, t, c, entry).unwrap_or(0);
    most.saturating_sub(u8::try_from(picked).unwrap_or(u8::MAX))
}

/// Objects that can make one more payment while leaving the remainder payable.
fn object_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    cost: ForObjects<L>,
    funds: Option<&Funds<L>>,
    activation: Option<&ActivationPayment<L>>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    let paying_objects = step(c);
    let left = paying_objects.left;
    let delving = paying_objects.part == DELVE_PART;
    let (action, chosen) = part_being_paid(s, t, entry, c);
    let mut objects: L::Queue<Opt<L>, OPTIONS> = Default::default();
    // What another part of a spell's cost taps pays for none of its mana.
    let kept = super::kept::reserved_by(s, t, entry);
    let able = candidates_through(
        s,
        t,
        c.player,
        itself(entry),
        action,
        chosen,
        s.entry_words(entry),
    ) & !(paying_objects.chosen
        | super::super::reduced::tapped(s, t)
        | super::escalate::reserved(s, t)
        | kept);
    // What a mana ability may take from the spell's other parts, which are checked with each answer.
    let other = if delving || funds.is_none() || activation.is_some() {
        None
    } else {
        other_parts(s, t, c, entry)?
    };
    let fewer = delve::after_delving::<L>(cost.cost, 1);
    let room = if delving {
        delving_room(s, t, c, entry)
    } else {
        0
    };
    // Cards from a graveyard are chosen from the bottom up (see `choices`): each set is
    // one sequence of answers, and a card leaves only those above it to choose after.
    let graveyard = s.graveyard(c.player);
    let from = graveyard_start(graveyard, &paying_objects);
    let (offered, above) = if chosen.zone == Zone::Graveyard {
        let order = graveyard.get(from..).unwrap_or_default();
        let offered = collapse_in_order(s, order.iter().copied().filter(|&g| able.contains(g)));
        (offered, Some(order))
    } else {
        (collapse(s, able), None)
    };
    Candidates::<L>::extend_options(&mut objects, offered, |out, slot| {
        let rest = Bitboard::single(slot) | kept;
        let later = match above {
            Some(order) => {
                let i = order
                    .iter()
                    .position(|&g| g == slot)
                    .expect("in the graveyard");
                order[i + 1..]
                    .iter()
                    .copied()
                    .filter(|&g| able.contains(g))
                    .collect()
            }
            None => able,
        };
        let paying = mana::Paying::of_cast(s, t, entry, c);
        let keeps = if delving {
            let split = delve::Split {
                cards: able,
                picked: paying_objects.chosen,
                later,
                most: left - 1,
                room,
            }
            .picking(slot);
            delve::picks_pay(s, t, c, entry, funds, cost.left(fewer), split)
        } else if paying_objects.part == waterbend::PART {
            waterbent_rest_pays(s, t, c, entry, funds, (cost.left(fewer), left - 1, rest))
        } else if let Some(activation) = activation {
            let funds = funds.expect("activation costs can spend mana");
            let after =
                outlets::simulate(s, t, |after, sink| pay_with(after, t, sink, action, slot))?;
            let reduced = after_free_substitutes(
                &after,
                t,
                funds,
                fewer,
                left - 1,
                later,
                activation.exclude | rest,
                paying,
            )?;
            activation.payable(&after, t, reduced)?
        } else if let Some(funds) = funds {
            keeps_payable_with_funds(
                (s, t, c.player, action, chosen.zone, slot),
                (funds, cost.left(fewer), left - 1, paying),
                later,
                (kept, other.as_ref()),
            )?
        } else {
            let most = (left - 1).min(
                u8::try_from(s.each_token(later & !kept).count().saturating_sub(1))
                    .unwrap_or(u8::MAX),
            );
            delve::after_delving::<L>(fewer, most).is_zero()
        };
        if keeps {
            out.push(Opt::Object(slot))?;
        }
        Ok(())
    })?;
    Ok(objects)
}

/// The other parts of the spell being cast that a mana ability could take from
/// ([`PermanentCost::contested`]).
fn other_parts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> Result<Option<PermanentCost<L>>, Full> {
    let exclude = super::kept::reserved_by(s, t, entry) | spent_by_entry(s, t, entry);
    PermanentCost::contested(
        s,
        t,
        c,
        entry,
        exclude,
        mana::Paying::of_cast(s, t, entry, c),
    )
}

/// Checks whether tapping `slot` leaves `cost` payable, and the `other` parts of the spell. For a token stack with multiplicity
/// above one, simulates splitting one token off and tapping it so the remaining tokens stay
/// available for the rest of the cost, matching `object_picks` when the player pays.
fn keeps_payable_with_funds<L: Layout>(
    (s, t, player, action, zone, slot): (
        &State<L>,
        &GameTable,
        crate::ids::Seat,
        CostAction,
        Zone,
        L::Slot,
    ),
    (funds, cost, most, paying): (&Funds<L>, ForObjects<L>, u8, mana::Paying<L>),
    later: Bitboard<L::Slot>,
    (kept, other): (Bitboard<L::Slot>, Option<&PermanentCost<L>>),
) -> Result<bool, Full> {
    let pays = |s: &State<L>, funds: &Funds<L>, later, exclude| match other {
        None => Ok(cost.pays_with_substitutes(s, t, funds, most, later, exclude, paying)),
        Some(other) => {
            let exclude = exclude | spent_by_entry(s, t, top(s));
            other.leaves_rest(s, t, funds, exclude, paying, cost, &|s, funds, spared| {
                let exclude = exclude | spared;
                cost.pays_with_substitutes(s, t, funds, most, later, exclude, paying)
            })
        }
    };
    if !(s.has_stacks()
        && action == CostAction::Tap
        && zone == Zone::Battlefield
        && s.multiplicity(slot) > 1)
    {
        let rest = Bitboard::single(slot) | kept;
        return pays(s, funds, later & !rest, rest);
    }
    let after = after_tapping_one(s, t, slot)?;
    let after_funds = Funds::of(&after, t, player)?;
    pays(&after, &after_funds, later & !kept, kept)
}

/// Simulates tapping one token for a mana symbol. The untapped tokens keep the original
/// slot, so they can still pay other symbols or make mana.
pub(in crate::casting) fn after_tapping_one<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<State<L>, Full> {
    outlets::simulate(s, t, |after, sink| {
        let one = crate::zones::tokens::stack::split_one(after, sink, slot)?;
        pay_with(after, t, sink, CostAction::Tap, one)
    })
}

fn substitute_mana_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    cost: PaymentCost<L>,
    activation: Option<&ActivationPayment<L>>,
) -> Result<bool, Full> {
    if let Some(activation) = activation {
        return activation.payable(s, t, cost);
    }
    let (kept, paying) = (
        super::kept::reserved_by(s, t, entry),
        mana::Paying::of_cast(s, t, entry, c),
    );
    match other_parts(s, t, c, entry)? {
        Some(other) => {
            let exclude = kept | spent_by_entry(s, t, entry);
            other.payable(s, t, cost, exclude, paying)
        }
        None => mana::payable(s, t, entry.controller(), cost, kept, paying),
    }
}

/// Whether the caster of the spell `entry` can still pay `cost`, waterbending up to `most` of its
/// generic mana with none of `used` ([`waterbend::pays`]).
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
fn waterbent_rest_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    funds: Option<&Funds<L>>,
    (cost, most, used): (ForObjects<L>, u8, Bitboard<L::Slot>),
) -> bool {
    let face = t.def(entry.card()).face(entry.face());
    let paying = mana::Paying::of_cast(s, t, entry, c);
    let player = entry.controller();
    let spell = entry.object().expect("a spell's card").slot;
    waterbend::pays(s, t, funds, player, spell, face, cost, most, used, paying)
}

/// Whether `player` can pay `cost`, paying up to `most` of its generic mana with one of
/// `objects` each rather than with mana (see CR 701.67a), and with no mana from `exclude`. An object
/// that makes no mana pays first. A source with an activation price may be worth more
/// tapped for the cost directly if the player cannot pay its price. One of `objects` that is in
/// `exclude` makes no mana, and pays.
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn payable_with_substitutes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    cost: PaymentCost<L>,
    most: u8,
    objects: Bitboard<L::Slot>,
    exclude: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
) -> bool {
    let Ok(sources) = funds.sources_for(s, t, paying) else {
        return mana::assumed_payable();
    };
    let free = objects & (!sources | exclude);
    let reduced = after_free_objects(s, cost, most, free);
    if funds.pays_without_outlets(s, t, reduced, exclude, paying)
        || (t.can(Capability::ManaOutlet)
            && funds.pays_with_outlet_substitutes(s, t, cost, exclude, paying, (free, most)))
    {
        return true;
    }
    // When every generic symbol may be paid by tapping, try each priced source
    // both ways, as for improvise. A waterbend tap (see CR 701.67a) comes
    // after mana abilities are activated (see CR 601.2g), so it cannot pay
    // another source's activation price.
    t.can_either(Capability::PricedMana, Capability::ManaChanges)
        && mana::most_generic(cost) <= u64::from(most)
        && !(objects & s.in_zone(Zone::Battlefield)).is_empty()
        && funds.pays_with_objects(s, t, cost, exclude, paying, objects, &|_| 0)
}

#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn after_free_substitutes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    cost: PaymentCost<L>,
    most: u8,
    objects: Bitboard<L::Slot>,
    exclude: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
) -> Result<PaymentCost<L>, Full> {
    let sources = funds.sources_for(s, t, paying)?;
    Ok(after_free_objects(
        s,
        cost,
        most,
        objects & !exclude & !sources,
    ))
}

fn after_free_objects<L: Layout>(
    s: &State<L>,
    cost: PaymentCost<L>,
    most: u8,
    free: Bitboard<L::Slot>,
) -> PaymentCost<L> {
    // None of these objects is a mana source. Only how many pay generic mana matters.
    // Count every token in a stack, matching `Funds::with_free_substitutes` and `pays_with_objects`.
    let free = u8::try_from(s.each_token(free).count()).unwrap_or(u8::MAX);
    delve::after_delving::<L>(cost, most.min(free))
}
