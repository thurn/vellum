//! Face-down permanents (see [CR 708](https://yawgatog.com/resources/magic-rules/#R708)): turning
//! a permanent face up for a morph or manifest cost, a special action (CR 116.2b). Manifesting a card
//! (see CR 701.40) is [`crate::actions::manifest`].
//!
//! A face-down permanent's face is [`FaceIx::DOWN`], whose characteristics are
//! [`crate::card::FACE_DOWN`]'s whichever card it is, so layers, triggers, filters and costs
//! read the 2/2 with no text through [`crate::card::CardDef::face`] like any face. What stays
//! hidden is its card: its controller knows it, the other player doesn't (architecture §13).
//!
//! An effect may also turn a permanent face up with nothing paid ([`turn_up_instruction`]).
//!
//! Implements: CR 116.2b, CR 701.40b, CR 701.40c, CR 701.40g, CR 702.37b, CR 702.37e, CR 712.12a
//!
//! A face-down permanent an effect cast face down may also be turned face up by a replacement
//! effect of its own, as it would be used ([`before_use`]).

use vellum_card::{Objects, Span};
use vellum_kernel::reference::Permanent;
use vellum_kernel::{Number as _, UnsignedNumber};

use crate::bitboard::Bitboard;
use crate::card::{
    CardDef, CastingOption, Chosen, Cost, CostAction, CostPart, Face, ManaCost, Measure, Part,
    Prompt, Purpose, Stop, Types,
};
use crate::casting::color_for_life::{self, special};
use crate::casting::parts;
use crate::continuous::layers;
use crate::continuous::rule_change::cant_turn_face_up;
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue, index};
use crate::mana;
use crate::profile::Payment;
use crate::replacement::event::{Event, Sink};
use crate::stack::trigger;
use crate::state::{
    AbilityMask, ColorForLife, Count, FaceUpPayment, PayingObjects, Pending, State, Zone,
};
use crate::table::GameTable;

/// The manifest and face-down-cast costs that can turn this permanent face up, in that order.
/// Paying the manifest cost means ([CR 701.40b](https://yawgatog.com/resources/magic-rules/#R70140b)): "show all
/// players that the card representing that permanent is a creature card and what that card's
/// mana cost is, pay that cost, then turn the permanent face up. ... (If the card representing
/// that permanent isn't a creature card or it doesn't have a mana cost, it can't be turned
/// face up this way.)" The card's characteristics are its front face's
/// (see [CR 712.6a](https://yawgatog.com/resources/magic-rules/#R7126a)), which is the face it
/// turns up ([CR 712.12a](https://yawgatog.com/resources/magic-rules/#R71212a)): "If it's
/// turned face up, it will have its front face up." No implemented creature card costs {0},
/// so a cost of nothing is no mana cost.
#[allow(
    clippy::disallowed_methods,
    reason = "a face-down card turns face up with its front face"
)]
fn face_up_costs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
) -> Result<[Option<Cost>; 2], Full> {
    let Some(def) = s.card_def(t, permanent.slot()) else {
        return Ok([None, None]);
    };
    // Only a card is turned face up: a token copy of a face-down permanent has no card
    // behind it (see CR 707.2 and see CR 708.2).
    let front = def.front();
    if front.types.intersects(Types::INSTANT.union(Types::SORCERY)) {
        return Ok([None, None]);
    }
    // CR 702.37e: "show all players what the permanent’s morph cost would be if it were
    // face up, pay that cost, then turn the permanent face up." A megamorph cost is a morph
    // cost (see CR 702.37b), and disguise's is paid the same way (see CR 702.168d).
    let mut morph = front
        .casting
        .iter()
        .find_map(|option| option.face_down_cast().map(|(cost, _)| cost));
    if morph.is_some() && !keeps_face_up_abilities(s, t, permanent, front)? {
        morph = None;
    }
    // CR 701.40c: "If a card with morph is manifested, its controller may turn that card
    // face up using either the procedure described in rule 702.37e ... or the procedure
    // described above to turn a manifested permanent face up." The same holds of disguise
    // (see CR 701.40d) and of a cloaked card (see CR 701.58c, see CR 701.58d).
    let manifest = (s.manifested(permanent.slot())
        && front.types.contains(Types::CREATURE)
        && !front.cost.is_zero())
    .then(|| Cost::mana(front.cost.with_x(0)));
    // Paying the face-down cast's cost does all that paying the same mana cost would, and
    // more for megamorph, so a second way to pay the same is not offered.
    if manifest.is_some() && manifest == morph {
        return Ok([None, morph]);
    }
    Ok([manifest, morph])
}

/// A face-down creature may be a noncreature face up. Apply the layers to that face
/// (CR 702.37e) before deciding whether an effect removes its morph or disguise ability.
/// These keywords are casting options, so only losing all abilities removes them.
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
    Ok({ copy.derived(permanent.slot()).lost } != L::AbilityMask::ALL)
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
    Ok(front.casting.contains(&CastingOption::Megamorph(cost))
        && keeps_face_up_abilities(s, t, permanent, front)?)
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
                || !mana_payable(s, t, player, cost)?)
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
            let paying = mana::Paying::NOTHING.owing(beside.saturating_add(life));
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
        [Some(cost), None] | [None, Some(cost)] => begin_payment(s, t, sink, permanent, cost),
        [None, None] => unreachable!("a permanent offered to turn face up"),
    }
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
    if s.profile().payment != Payment::Manual {
        let greedy = s.profile().payment == Payment::Greedy;
        let mut as_paid = remaining;
        let plans = plans(
            s,
            t,
            sink,
            player,
            &mut as_paid,
            greedy,
            mana::Paying::NOTHING,
        )?;
        debug_assert!(!plans.is_empty(), "a cost offered is payable");
        if let Some(plan) = plans.only()
            && !crate::turn::stops::asks_payment(s, player)
        {
            pay_plan(s, t, sink, player, as_paid, plan, mana::Paying::NOTHING)?;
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
        FaceUpPayment::Mana(remaining) => remaining,
        FaceUpPayment::Objects(paying) => {
            let (action, chosen) = chosen_part(cost, paying.part);
            let objects = parts::candidates(s, t, player, slot, action, &chosen) & !paying.chosen;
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
    let paying = mana::Paying::NOTHING;
    special_action_payment(s, t, sink, player, remaining, paying)
}

/// The question of paying `remaining`, the mana cost of the special action `paying` names: a
/// payment plan, or under manual payment the next source (§10).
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
                remaining,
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
            return begin_payment(s, t, sink, permanent, selected);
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
    let remaining = pay_mana(s, t, sink, player, remaining, option, mana::Paying::NOTHING)?;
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
        ManaCost {
            generic: N::ZERO,
            symbols: [0; 6],
            x: 0,
            hybrid: vellum_card::Hybrid::NONE,
        }
    } else {
        let option = mana::ManualOption::from_opt(option).expect("a manual payment option");
        mana::manual_pay(s, t, sink, player, remaining, option, paying)?.0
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
        CostPart::Chosen(action, chosen) => parts::payable(s, t, player, slot, action, &chosen),
        CostPart::This(_)
        | CostPart::Loyalty(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::Mill(_)
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::Behold(_)
        | CostPart::ItsManaCost
        | CostPart::Granter(_) => {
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
                parts::pay_player_counters(s, sink, player, kind, amount);
            }
            CostPart::Life(amount) => {
                life::lose(&mut Game::new(s, t, sink), player, L::Life::from(amount))?;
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
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::Mill(_)
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::Behold(_)
            | CostPart::ItsManaCost
            | CostPart::Granter(_) => {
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
        turn_up(s, t, sink, permanent, player)?;
    }
    Ok(())
}

/// Turns the face-down `permanent` face up, as `by` does with the special action or an effect
/// they control. It is the same permanent (see [CR 708.8]): "Any abilities relating to the
/// permanent entering the battlefield don't trigger and don't have any effect, because the
/// permanent has already entered the battlefield." So only what triggers on its turning face up
/// does.
///
/// [CR 708.8]: https://yawgatog.com/resources/magic-rules/#R7088
fn turn_up<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    by: Seat,
) -> Result<(), Full> {
    s.turn_face_up(t, permanent);
    note_face_down_play(s, t, by)?;
    layers::refresh(s, t, sink)?;
    crate::game::designations::check_permanents(s, t, sink)?;
    let turned = Event::TurnedFaceUp {
        object: permanent.into(),
    };
    trigger::match_event(s, t, &turned)
}

/// Notes for the turn that a permanent entered face down under `player`'s control or that
/// `player` turned one face up ([`Count::FaceDownPlays`]), once however often either happens.
/// Nothing, in a game with no card that asks.
pub(crate) fn note_face_down_play<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<(), Full> {
    let noted = s.counted(t, Count::FaceDownPlays, Span::ThisTurn, player);
    if noted.is_zero() {
        s.count(t, Count::FaceDownPlays, player)?;
    }
    Ok(())
}

/// Whether an effect that turns the permanent in `slot` face up would do so: it is face down, a
/// card that isn't an instant or sorcery card represents it (see CR 701.40g), and nothing says
/// that it can't be turned face up.
pub(crate) fn can_turn_up<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.object(slot).face().is_face_down()
        && !cant_turn_face_up(s, t, slot)
        && s.card_def(t, slot)
            .is_some_and(|card| !is_instant_or_sorcery(card))
}

/// Whether the front face of `card`, which a face-down permanent turns up with, is an instant or
/// a sorcery.
#[allow(
    clippy::disallowed_methods,
    reason = "a face-down card turns face up with its front face"
)]
fn is_instant_or_sorcery(card: &CardDef) -> bool {
    card.front().is_instant_or_sorcery()
}

/// Whether the object in `slot` is face down and an instant or sorcery card is what lies there. A
/// card exiled face down has no types to read, and still can't enter the battlefield (see
/// CR 400.4a).
#[inline]
pub(crate) fn hides_instant_or_sorcery<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    s.object(slot).face().is_face_down() && s.card_def(t, slot).is_some_and(is_instant_or_sorcery)
}

/// [`vellum_card::Effect::TurnFaceUp`]: "turn [permanents] face up", with nothing paid. A
/// face-down permanent represented by an instant or sorcery card is only revealed ([CR 701.40g]):
/// "If a manifested permanent that's represented by an instant or sorcery card would turn face up,
/// its controller reveals it and leaves it face down." A face-down card in exile is turned up
/// whatever card it is, as The Creation of Avacyn says ([`State::turn_face_up_in_exile`]). The
/// outcome is the objects turned up.
///
/// [CR 701.40g]: https://yawgatog.com/resources/magic-rules/#R70140g
pub(crate) fn turn_up_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let named = run.scene().objects(objects);
    let by = run.you();
    let mut turned = Bitboard::EMPTY;
    let exiled = named & run.state().in_zone(Zone::Exile);
    for &slot in run.in_game_order(exiled)?.iter() {
        let game = run.game();
        if game.state.object(slot).face().is_face_down() {
            game.state.turn_face_up_in_exile(game.sink, by, slot);
            turned.insert(slot);
        }
    }
    let named = run.permanents(objects).slots();
    for &slot in run.in_game_order(named)?.iter() {
        let (game, _) = run.resolving();
        let (s, t) = (&mut *game.state, game.table);
        let down = s.object(slot).face().is_face_down();
        if can_turn_up(s, t, slot) {
            let permanent = s.permanent_at(slot).expect("a permanent named");
            turn_up(s, t, game.sink, permanent, by)?;
            turned.insert(slot);
        } else if down
            && !cant_turn_face_up(s, t, slot)
            && s.card_def(t, slot).is_some_and(is_instant_or_sorcery)
        {
            s.reveal(game.sink, s.controller(slot), slot);
        }
    }
    Ok(Outcome::acted_on(run.state(), turned))
}

/// Turns the face-down permanent in `slot` face up first if it would now be used and remembers
/// that it is turned face up then ([`crate::state::Memo::TurnsUpWhenUsed`]): Illusionary
/// Mask's "If the creature that spell becomes as it resolves has not been turned face up and
/// would assign or deal damage, be dealt damage, or become tapped, instead it's turned face up
/// and assigns or deals damage, is dealt damage, or becomes tapped." The event that would use
/// it then happens to the permanent face up. The rules call this as the permanent would
/// become tapped, assign combat damage, or deal or be dealt damage.
///
/// Turning it face up uses no stack and can't be responded to, as the card's ruling says of a
/// replacement effect (see [CR 614.1a]): "Effects that use the word 'instead' are replacement
/// effects." It applies before any other replacement or prevention of the same event, which
/// all still apply to the permanent face up. One AND in a game where nothing is cast face
/// down.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[inline]
pub(crate) fn before_use<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if !t.can(crate::table::Capability::Morph) {
        return Ok(());
    }
    turn_up_if_used(s, t, sink, slot)
}

#[cold]
#[inline(never)]
fn turn_up_if_used<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if !s.object(slot).face().is_face_down()
        || !s.turns_up_when_used(slot)
        || cant_turn_face_up(s, t, slot)
    {
        return Ok(());
    }
    let Some(permanent) = s.permanent_at(slot) else {
        return Ok(());
    };
    let controller = s.controller(slot);
    turn_up(s, t, sink, permanent, controller)
}
