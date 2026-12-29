//! Face-down permanents (see [CR 708](https://yawgatog.com/resources/magic-rules/#R708)): turning
//! a permanent face up for a morph or manifest cost, a special action (CR 116.2b). Manifesting a card
//! (see CR 701.40) is [`crate::actions::manifest`].
//!
//! A face-down permanent's face is [`FaceIx::DOWN`], whose characteristics are
//! [`crate::card::FACE_DOWN`]'s whichever card it is, so layers, triggers, filters and costs
//! read the 2/2 with no text through [`crate::card::CardDef::face`] like any face. What stays
//! hidden is its card: its controller knows it, the other player doesn't (architecture §13).
//!
//! This module pays for the special action. What happens as the permanent turns, and the ways it
//! is turned with nothing paid, are [`turn_up`].
//!
//! Implements: CR 107.3d, CR 116.2b, CR 701.40b, CR 701.40c, CR 702.37b, CR 702.37e, CR 712.12a

use vellum_card::ActionSet;
use vellum_kernel::reference::Permanent;
use vellum_kernel::{Number as _, UnsignedNumber};

use crate::bitboard::Bitboard;
use crate::card::{
    CastingOption, Chosen, Cost, CostAction, CostPart, Face, ManaCost, Measure, Part, Prompt,
    Purpose, Types,
};
use crate::casting::color_for_life::{self, special};
use crate::casting::{affordable_x_options, parts};
use crate::continuous::layers;
use crate::continuous::rule_change::{as_paid, cant_turn_face_up};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::interpret;
use crate::layout::{Layout, Queue, index};
use crate::mana;
use crate::profile::Payment;
use crate::replacement::event::Sink;
use crate::state::{AbilityMask, ColorForLife, FaceUpPayment, PayingObjects, Pending, State};
use crate::table::{Capability, GameTable};

mod turn_up;
mod ways;

use turn_up::turned_up;
pub(crate) use turn_up::{
    before_use, can_turn_up, hides_instant_or_sorcery, note_face_down_play, turn_up_instruction,
};

/// The manifest and face-down-cast costs that can turn this permanent face up, in that order.
/// Paying the manifest cost means ([CR 701.40b](https://yawgatog.com/resources/magic-rules/#R70140b)): "show all
/// players that the card representing that permanent is a creature card and what that card's
/// mana cost is, pay that cost, then turn the permanent face up. ... (If the card representing
/// that permanent isn't a creature card or it doesn't have a mana cost, it can't be turned
/// face up this way.)" The card's characteristics are its front face's
/// (see [CR 712.6a](https://yawgatog.com/resources/magic-rules/#R7126a)), which is the face it
/// turns up ([CR 712.12a](https://yawgatog.com/resources/magic-rules/#R71212a)): "If it's
/// turned face up, it will have its front face up." A printed {0} and an absent mana cost
/// have the same mana symbols in the engine. Only the former sets [`Face::has_mana_cost`].
#[allow(
    clippy::disallowed_methods,
    reason = "a face-down card turns face up with its front face"
)]
fn face_up_costs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
) -> Result<[Option<Cost>; 2], Full> {
    let slot = permanent.slot();
    // A copy effect changes the morph cost, and not the card a manifested permanent pays for.
    let (Some(def), Some(card)) = (s.card_def(t, slot), s.represented_def(t, slot)) else {
        return Ok([None, None]);
    };
    // Only a card is turned face up: a token copy of a face-down permanent has no card
    // behind it (see CR 707.2 and see CR 708.2).
    let front = def.front();
    let held = card.front();
    if held.types.intersects(Types::INSTANT.union(Types::SORCERY)) {
        return Ok([None, None]);
    }
    // CR 702.37e: "show all players what the permanent’s morph cost would be if it were
    // face up, pay that cost, then turn the permanent face up." A megamorph cost is a morph
    // cost (see CR 702.37b), and disguise's is paid the same way (see CR 702.168d).
    let option = (front.casting.iter()).find(|option| option.face_down_cast().is_some());
    let mut morph = option.and_then(|option| option.face_down_cast().map(|(cost, _)| cost));
    if morph.is_some() && !keeps_face_up_abilities(s, t, permanent, front)? {
        morph = None;
    }
    if let Some(cost) = &mut morph {
        if let Some(&CastingOption::DisguiseReduced { less, .. }) = option {
            cost.mana.generic = reduced_generic(s, t, permanent, cost.mana, less)?;
        } else if matches!(
            option,
            Some(CastingOption::Morph(_) | CastingOption::Megamorph(_))
        ) {
            cost.mana =
                crate::continuous::morph_cost::increase(s, t, s.controller(slot), cost.mana);
        }
    }
    // CR 701.40c: "If a card with morph is manifested, its controller may turn that card
    // face up using either the procedure described in rule 702.37e ... or the procedure
    // described above to turn a manifested permanent face up." The same holds of disguise
    // (see CR 701.40d) and of a cloaked card (see CR 701.58c, see CR 701.58d).
    let manifest = (s.manifested(permanent.slot())
        && held.types.contains(Types::CREATURE)
        && held.has_mana_cost)
        // Its {X} stays in it, for mana spent only on costs that have one. X is 0 as it is paid.
        .then(|| Cost::mana(held.cost));
    // Paying the face-down cast's cost does all that paying the same mana cost would, and
    // more for megamorph, so a second way to pay the same is not offered.
    if manifest.is_some() && manifest == morph {
        return Ok([None, morph]);
    }
    Ok([manifest, morph])
}

/// The generic mana left of `mana`, a disguise cost, that is reduced by {1} for each of what `less`
/// counts for the permanent's controller, whoever owns its card. Only generic mana is reduced (see
/// [CR 118.7a]): "They can't affect the colored or colorless mana components of that cost." The
/// cost the player goes on to pay is the one found as they begin, so it stays the same while they
/// make mana for it.
///
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
#[cold]
#[inline(never)]
fn reduced_generic<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    mana: ManaCost,
    less: &crate::card::Amount,
) -> Result<u8, Full> {
    let slot = permanent.slot();
    let less = interpret::amount_for(s, t, slot, s.controller(slot), *less)?;
    Ok(mana
        .generic
        .saturating_sub(u8::try_from(less).unwrap_or(u8::MAX)))
}

/// A face-down creature may be a noncreature face up. Apply the layers to that face
/// (CR 702.37e) before deciding whether an effect removes its morph or disguise ability.
/// These keywords are casting options, so only losing all abilities, or all but mana abilities,
/// removes them.
fn keeps_face_up_abilities<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    front: &Face,
) -> Result<bool, Full> {
    if !s.abilities_may_be_lost()
        && !s.is_derived_stale()
        && !front.abilities.iter().any(|a| a.layer().is_some())
    {
        return Ok(true);
    }
    let mut copy = s.clone();
    copy.turn_face_up(t, permanent);
    layers::refresh(&mut copy, t, &mut Sink::off())?;
    Ok(!{ copy.derived(permanent.slot()).lost }.beyond_mana())
}

/// Paying an equal manifest cost counts as paying megamorph only when the permanent
/// would have megamorph face up (CR 702.37b, CR 702.37e).
#[allow(
    clippy::disallowed_methods,
    reason = "a face-down card turns face up with its front face"
)]
fn pays_megamorph<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    cost: Cost,
) -> Result<bool, Full> {
    let Some(def) = s.card_def(t, permanent.slot()) else {
        return Ok(false);
    };
    let front = def.front();
    // The cost paid has its X announced, which the permanent remembers.
    let x = s.x_of(permanent.slot()).to_u64();
    // The costs are equal where they ask for the same payment, with or without an {X}.
    let paid = cost.mana.with_x(0);
    let megamorph = front.casting.iter().any(|option| {
        matches!(option, CastingOption::Megamorph(printed)
            if printed.mana.with_x(x) == paid && printed.parts() == cost.parts())
    });
    Ok(megamorph && keeps_face_up_abilities(s, t, permanent, front)?)
}

/// Appends the special actions turning a face-down permanent `player` controls face up, for
/// those they can pay for
/// ([CR 116.2b](https://yawgatog.com/resources/magic-rules/#R1162b)): "Turning a face-down
/// creature face up is a special action. A player can take this action any time they have
/// priority."
pub(crate) fn face_up_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if !s.any_face_down() {
        return Ok(());
    }
    for &slot in s.battlefield() {
        if !s.object(slot).face().is_face_down()
            || s.controller(slot) != player
            || cant_turn_face_up(s, t, slot)
        {
            continue;
        }
        let permanent = s
            .permanent_at(slot)
            .expect("a slot of the battlefield list");
        if available_costs(s, t, player, permanent)?
            .iter()
            .any(Option::is_some)
        {
            out.push(Opt::TurnFaceUp(slot))?;
        }
    }
    Ok(())
}

/// What paying `cost` to turn the face-down permanent in `slot` face up is a payment for, which
/// mana kept for that action may pay (see CR 106.6), some of it only while the permanent is a
/// creature, and some only for one of the ways to turn it up ([`ways::paid_by`]).
/// A game whose cards make no restricted mana reads nothing of the permanent.
pub(crate) fn turning_up<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    cost: &Cost,
) -> Result<mana::Paying<L>, Full> {
    if !t.can(Capability::RemembersMana) {
        return Ok(mana::Paying::NOTHING);
    }
    let action = if s.types(t, slot).contains(Types::CREATURE) {
        ActionSet::TURN_FACE_UP.union(ActionSet::TURN_CREATURE_FACE_UP)
    } else {
        ActionSet::TURN_FACE_UP
    };
    let action = action.union(ways::paid_by(s, t, slot, cost)?);
    Ok(mana::Paying::taking(t, action).with_colorless(mana::has_colorless_symbol(&cost.mana)))
}

fn available_costs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    permanent: Permanent<L>,
) -> Result<[Option<Cost>; 2], Full> {
    let mut costs = face_up_costs(s, t, permanent)?;
    for option in &mut costs {
        if let Some(cost) = *option
            && (!other_parts_payable(s, t, player, permanent, cost)
                || !mana_payable(s, t, player, permanent.slot(), cost)?)
        {
            *option = None;
        }
    }
    Ok(costs)
}

/// Whether `player` can pay the mana of `cost`, some of whose symbols a rule may let them pay with
/// life.
fn mana_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    cost: Cost,
) -> Result<bool, Full> {
    let beside = special::life_beside(&cost);
    color_for_life::payable_so(
        s,
        t,
        player,
        cost.mana.with_x(0),
        beside.into(),
        |mana, life| {
            let paying = turning_up(s, t, slot, &cost)?
                .owing(beside.saturating_add(life))
                .with_x(cost.mana.x > 0);
            let mana = as_paid(s, t, player, mana)?;
            mana::payable_without_outlets(s, t, player, mana, Bitboard::EMPTY, paying)
        },
    )
}

/// The least life `player` must pay for symbols of a color in the mana cost of turning the
/// permanent in `slot` face up, for the first of its costs they can pay.
pub(crate) fn least_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<u8, Full> {
    let Some(permanent) = s.permanent_at(slot) else {
        return Ok(0);
    };
    match available_costs(s, t, player, permanent)? {
        [Some(cost), _] | [None, Some(cost)] => {
            special::least_life(s, t, player, ColorForLife::FacingUp { slot, cost })
        }
        [None, None] => Ok(0),
    }
}

/// Begins turning the face-down permanent in `slot` face up: pays its mana cost by the one
/// payment plan there is, or asks how, then turns it face up.
///
/// See [CR 116.3](https://yawgatog.com/resources/magic-rules/#R1163): "If a player takes a special
/// action, that player receives priority afterward."
pub(crate) fn begin_turning_face_up<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    s.give_priority(player);
    let permanent = (s.permanent_at(slot)).expect("a permanent offered to turn face up");
    match available_costs(s, t, player, permanent)? {
        [Some(cost), Some(morph)] => {
            s.ask(Pending::TurningFaceUp {
                slot,
                cost,
                payment: FaceUpPayment::ChooseCost { morph },
            });
            Ok(())
        }
        [Some(cost), None] | [None, Some(cost)] => announce_x(s, t, sink, permanent, cost),
        [None, None] => unreachable!("a permanent offered to turn face up"),
    }
}

/// `cost` with `x` as the value of its X, which is added to its generic mana. The cost keeps its
/// count of {X} symbols, because it still contains {X} when X is 0, and mana that may be spent
/// only on such costs has to see it. The mana to pay is `mana.with_x(0)`.
fn with_x(mut cost: Cost, x: u64) -> Cost {
    let symbols = cost.mana.x;
    cost.mana = cost.mana.with_x(x);
    cost.mana.x = symbols;
    cost
}

/// The values of X that `player` can pay `cost` with. The cost holds at most 255 generic mana.
#[cold]
#[inline(never)]
fn x_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    cost: Cost,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    affordable_x_options::<L>(0, |x| {
        let generic =
            (u64::from(cost.mana.x).saturating_mul(x)).saturating_add(u64::from(cost.mana.generic));
        Ok(u8::try_from(generic).is_ok() && mana_payable(s, t, player, slot, with_x(cost, x))?)
    })
}

/// Asks for the value of X in `cost`, if it has one and more than one value can be paid, and
/// goes on to pay it. The X is chosen first ([CR 107.3d]): "If a cost associated with a special
/// action, such as a suspend cost or a morph cost, has an {X} or an X in it, the value of X is
/// chosen by the player taking the special action immediately before they pay that cost." The
/// permanent remembers it for its abilities (see CR 702.168e), and forgets any X it had when the
/// cost has none.
///
/// [CR 107.3d]: https://yawgatog.com/resources/magic-rules/#R1073d
fn announce_x<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    cost: Cost,
) -> Result<(), Full> {
    let slot = permanent.slot();
    if cost.mana.x != 0 && x_options(s, t, s.controller(slot), slot, cost)?.len() > 1 {
        s.ask(Pending::TurningFaceUp {
            slot,
            cost,
            payment: FaceUpPayment::ChooseX,
        });
        return Ok(());
    }
    pay_with_x(s, t, sink, permanent, cost, L::Count::ZERO)
}

/// Has the permanent remember `x` as its X and begins paying `cost` with it.
fn pay_with_x<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    cost: Cost,
    x: L::Count,
) -> Result<(), Full> {
    s.take_x(permanent.slot(), x)?;
    begin_payment(s, t, sink, permanent, with_x(cost, x.to_u64()))
}

fn begin_payment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    cost: Cost,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let Some(paid) = special::before(s, t, ColorForLife::FacingUp { slot, cost })? else {
        return Ok(());
    };
    pay_rest(
        s,
        t,
        sink,
        permanent,
        cost,
        paid.left_of(cost.mana.with_x(0)),
    )
}

/// Pays `remaining`, what is left of the mana of `cost` once some of its symbols may have been
/// paid with life, and then the cost's other parts.
pub(crate) fn pay_rest<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    cost: Cost,
    remaining: ManaCost,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let player = s.controller(slot);
    if remaining.is_zero() {
        return pay_other_parts(s, t, sink, permanent, cost, 0);
    }
    let paying = turning_up(s, t, slot, &cost)?.with_x(cost.mana.x > 0);
    if s.profile().payment != Payment::Manual {
        let greedy = s.profile().payment == Payment::Greedy;
        let mut as_paid = remaining;
        let plans = plans(s, t, sink, player, &mut as_paid, greedy, paying)?;
        debug_assert!(!plans.is_empty(), "a cost offered is payable");
        if let Some(plan) = plans.only()
            && !crate::turn::stops::asks_payment(s, player)
        {
            pay_plan(s, t, sink, player, as_paid, plan, paying)?;
            return pay_other_parts(s, t, sink, permanent, cost, 0);
        }
    }
    s.ask(Pending::TurningFaceUp {
        slot,
        cost,
        payment: FaceUpPayment::Mana(remaining),
    });
    Ok(())
}

/// The question of a permanent being turned face up: a payment plan, or under manual
/// payment the next source (§10).
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    cost: Cost,
    payment: FaceUpPayment<L>,
) -> Result<Decision<L>, Full> {
    let player = s.controller(slot);
    let remaining = match payment {
        FaceUpPayment::ChooseCost { .. } => {
            let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
            options.push(Opt::Plan(index::<L>(0)))?;
            options.push(Opt::Plan(index::<L>(1)))?;
            return Ok(Decision {
                player,
                decider: player,
                kind: DecisionKind::PaymentPlan,
                candidates: Candidates::Options(options),
                prompt: Prompt::new(Purpose::Mana).part(Part::Plan),
                about: Bitboard::single(slot),
                filter: None,
            });
        }
        FaceUpPayment::ChooseX => {
            return Ok(Decision {
                player,
                decider: player,
                kind: DecisionKind::X,
                candidates: Candidates::Options(x_options(s, t, player, slot, cost)?),
                prompt: Prompt::new(Purpose::X),
                about: Bitboard::single(slot),
                filter: None,
            });
        }
        FaceUpPayment::Mana(remaining)
            if remaining.is_zero() && !s.object(slot).face().is_face_down() =>
        {
            return turn_up::choice_decision(s, t, slot);
        }
        FaceUpPayment::Mana(remaining) => remaining,
        FaceUpPayment::Objects(paying) => {
            let (action, chosen) = chosen_part(cost, paying.part);
            let objects =
                parts::outside_casting(s, t, player, slot, action, &chosen) & !paying.chosen;
            return Ok(Decision {
                player,
                decider: player,
                kind: DecisionKind::ChooseObject,
                candidates: Candidates::Objects(collapse(s, objects)),
                prompt: Prompt::new(parts::purpose(action, &chosen)).most(u16::from(paying.left)),
                about: Bitboard::EMPTY,
                filter: None,
            });
        }
    };
    let paying = turning_up(s, t, slot, &cost)?.with_x(cost.mana.x > 0);
    special_action_payment(s, t, sink, player, remaining, paying)
}

/// The question of paying `remaining`, the mana cost of the special action `paying` names: a
/// payment plan, or under manual payment the next source (§10).
#[cold]
#[inline(never)]
pub(crate) fn special_action_payment<L: Layout, N: UnsignedNumber>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    remaining: ManaCost<N>,
    paying: mana::Paying<L>,
) -> Result<Decision<L>, Full> {
    let (kind, part, list) = if s.profile().payment == Payment::Manual {
        (
            DecisionKind::ManaPayment,
            Part::Pick,
            mana::ManualOption::<L>::into_opts(mana::manual_options(
                s,
                t,
                player,
                as_paid(s, t, player, remaining)?,
                Bitboard::EMPTY,
                paying,
            )?),
        )
    } else {
        let plans = plans(s, t, sink, player, &mut { remaining }, false, paying)?;
        let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
        for i in 0..plans.len() {
            list.push(Opt::Plan(index::<L>(i)))?;
        }
        (DecisionKind::PaymentPlan, Part::Plan, list)
    };
    let shown = ManaCost {
        generic: remaining.generic.to_u8_saturating(),
        symbols: remaining.symbols,
        x: remaining.x,
        hybrid: remaining.hybrid,
    };
    Ok(Decision {
        player,
        decider: player,
        kind,
        candidates: Candidates::Options(list),
        prompt: Prompt::new(Purpose::Mana).cost(shown).part(part),
        about: Bitboard::EMPTY,
        filter: None,
    })
}

/// Applies an answer to the question of a permanent being turned face up.
pub(crate) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    cost: Cost,
    payment: FaceUpPayment<L>,
    option: Opt<L>,
) -> Result<(), Full> {
    // The question is answered in the state that asked it, where the permanent is.
    let permanent = (s.permanent_at(slot)).expect("the permanent being turned face up");
    let player = s.controller(slot);
    let remaining = match payment {
        FaceUpPayment::ChooseCost { morph } => {
            let Opt::Plan(i) = option else {
                unreachable!("the chosen way to turn face up");
            };
            let selected = if Into::<usize>::into(i) == 0 {
                cost
            } else {
                morph
            };
            return announce_x(s, t, sink, permanent, selected);
        }
        FaceUpPayment::ChooseX => {
            let Opt::Number(x) = option else {
                unreachable!("a value of X");
            };
            return pay_with_x(s, t, sink, permanent, cost, x);
        }
        FaceUpPayment::Mana(remaining)
            if remaining.is_zero() && !s.object(slot).face().is_face_down() =>
        {
            s.settle_question();
            return turn_up::finish_with_choice(s, t, sink, permanent, player, option);
        }
        FaceUpPayment::Mana(remaining) => remaining,
        FaceUpPayment::Objects(mut paying) => {
            let Opt::Object(object) = option else {
                unreachable!("a choice of object to pay with");
            };
            paying.chosen.insert(object);
            paying.left -= 1;
            if paying.left != 0 {
                s.ask(Pending::TurningFaceUp {
                    slot,
                    cost,
                    payment: FaceUpPayment::Objects(paying),
                });
                return Ok(());
            }
            let (action, chosen) = chosen_part(cost, paying.part);
            parts::pay_with_all(s, t, sink, action, &chosen, player, paying.chosen)?;
            s.end_event();
            // The permanent may have paid for itself.
            let Some(permanent) = s.permanent(permanent.into()) else {
                s.settle_question();
                return Ok(());
            };
            return pay_other_parts(s, t, sink, permanent, cost, paying.part + 1);
        }
    };
    let paying = turning_up(s, t, slot, &cost)?.with_x(cost.mana.x > 0);
    let remaining = pay_mana(s, t, sink, player, remaining, option, paying)?;
    if remaining.is_zero() {
        pay_other_parts(s, t, sink, permanent, cost, 0)
    } else {
        s.ask(Pending::TurningFaceUp {
            slot,
            cost,
            payment: FaceUpPayment::Mana(remaining),
        });
        Ok(())
    }
}

/// The payment plans for the special action's mana cost, `remaining`, which is set to the cost
/// they pay where it has monocolored hybrid symbols (`mana::plans_matching`).
pub(crate) fn plans<L: Layout, N: UnsignedNumber>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    remaining: &mut ManaCost<N>,
    greedy: bool,
    paying: mana::Paying<L>,
) -> Result<mana::Plans<L>, Full> {
    let none = Bitboard::EMPTY;
    *remaining = as_paid(s, t, player, *remaining)?;
    mana::plans_matching(s, t, player, remaining, none, paying, |cost| {
        mana::plans(s, t, sink, player, cost, none, greedy, paying)
    })
}

pub(crate) fn pay_plan<L: Layout, N: UnsignedNumber>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    remaining: ManaCost<N>,
    plan: mana::PlanRef<'_, L>,
    paying: mana::Paying<L>,
) -> Result<(), Full> {
    mana::pay(s, t, sink, player, remaining, Bitboard::EMPTY, plan, paying)?;
    Ok(())
}

/// The part of the cost that takes chosen objects, at `part`.
fn chosen_part(cost: Cost, part: u8) -> (CostAction, Chosen) {
    let CostPart::Chosen(action, chosen) = cost.parts()[usize::from(part)] else {
        unreachable!("this part takes chosen objects");
    };
    (action, chosen)
}

/// Pays a mana plan or takes one step of manual payment for the special action.
pub(crate) fn pay_mana<L: Layout, N: UnsignedNumber>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    mut remaining: ManaCost<N>,
    option: Opt<L>,
    paying: mana::Paying<L>,
) -> Result<ManaCost<N>, Full> {
    Ok(if let Opt::Plan(i) = option {
        let plans = plans(s, t, sink, player, &mut remaining, false, paying)?;
        pay_plan(
            s,
            t,
            sink,
            player,
            remaining,
            plans.get(i.into()).expect("an offered plan"),
            paying,
        )?;
        ManaCost::NONE.map_generic(|_| N::ZERO)
    } else {
        let option = mana::ManualOption::from_opt(option).expect("a manual payment option");
        let matched = as_paid(s, t, player, remaining)?;
        let left = mana::manual_pay(s, t, sink, player, matched, option, paying)?.0;
        crate::continuous::rule_change::unpaid(remaining, matched, left)
    })
}

// See CR 118.3: "A player can't pay a cost without having the necessary resources to pay it fully."
fn other_parts_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    permanent: Permanent<L>,
    cost: Cost,
) -> bool {
    let slot = permanent.slot();
    cost.parts().iter().all(|part| match *part {
        CostPart::Life(amount) => life::can_pay(s, t, player, amount),
        CostPart::PayCounters(kind, _) => {
            parts::counter_parts_fit(s, t, player, kind, || cost.parts().iter())
        }
        CostPart::Chosen(action, chosen) => {
            let Measure::Count(n) = chosen.measure else {
                unreachable!("the card table refuses unsupported morph costs");
            };
            s.count_objects(parts::outside_casting(s, t, player, slot, action, &chosen))
                >= u64::from(n)
        }
        CostPart::This(_)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. }
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::OpponentGainsLife(_)
        | CostPart::TargetOpponentDraws(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_) => {
            unreachable!("the card table refuses unsupported morph costs")
        }
    })
}

/// Pays the nonmana parts of the morph cost (CR 702.37e). The object remains face down
/// until the entire cost is paid, and the ability created by turning it up can then trigger.
fn pay_other_parts<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    cost: Cost,
    from: u8,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let player = s.controller(slot);
    for (part, &part_cost) in (from..).zip(cost.parts().iter().skip(usize::from(from))) {
        match part_cost {
            CostPart::PayCounters(kind, amount) => {
                parts::pay_player_counters(s, t, sink, player, kind, amount)?;
            }
            CostPart::Life(amount) => {
                life::pay(&mut Game::new(s, t, sink), player, L::Life::from(amount))?;
            }
            CostPart::Chosen(_, chosen) => {
                let Measure::Count(count) = chosen.measure else {
                    unreachable!("the card table refuses unsupported morph costs");
                };
                if count > 0 {
                    let payment = FaceUpPayment::Objects(PayingObjects::start(part, count));
                    s.ask(Pending::TurningFaceUp {
                        slot,
                        cost,
                        payment,
                    });
                    return Ok(());
                }
            }
            CostPart::This(_)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. }
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::OpponentGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_) => {
                unreachable!("the card table refuses unsupported morph costs")
            }
        }
    }
    s.settle_question();
    // A mana ability that paid the cost may have sacrificed it.
    if let Some(permanent) = s.permanent(permanent.into()) {
        // CR 702.37b: "As this permanent is turned face up, put a +1/+1 counter on it if its
        // megamorph cost was paid to turn it face up." Put on as it turns, it is there before
        // any ability that triggers on its turning face up.
        if pays_megamorph(s, t, permanent, cost)? {
            // The keyword's static ability puts it, so an effect does.
            let mut game = Game::new(s, t, sink);
            let plus_one = crate::state::CounterKind::PlusOne;
            let by =
                crate::zones::counters::Putter::effect(game.state.controller(permanent.slot()));
            crate::zones::counters::add(&mut game, permanent, plus_one, 1u8.into(), by)?;
        }
        turned_up(s, t, sink, permanent, player, true)?;
    }
    Ok(())
}
