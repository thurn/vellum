//! The question the machine of casting a spell or activating an ability asks at each step,
//! and how an answer moves it on.
//!
//! Implements: none. Asks and applies the choices of the steps its parent module implements.

use super::super::assist;
use super::super::chosen_opponent;
use super::super::costs::total_cost;
use super::super::divide;
use super::super::mana_payment::{self, OpenPlans};
use super::super::parts;
use super::super::phyrexian;
use super::super::replicate;
use super::super::targets::{options_with_limit, target_candidates};
use super::{
    advance, after_offer, announcing, begin_announcing, pay_total, settle_optional_payment,
    splice_or_announce, target_spec, top,
};
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue, UnsignedNumber as _, index};
use crate::replacement::event::Sink;
use crate::state::{CastKind, CastStep, Casting, State, Target};
use crate::table::{Capability, GameTable};
use vellum_card::PerPlayer;

/// Records on `target`, the permanent at `slot`, the player it is chosen for, where its
/// spec is "for each opponent/player, ... that player controls" (see CR 601.2c). With one opponent
/// there is nothing to tell apart.
pub(in crate::casting) fn chosen_for_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    target: Target<L>,
    slot: L::Slot,
) -> Target<L> {
    let entry = top(s);
    let told_apart = |per| match per {
        PerPlayer::No => false,
        PerPlayer::Opponent => s.opponents_of(entry.controller()).count() > 1,
        // The poison of a lone opponent is not read again, so the target says it was theirs.
        PerPlayer::All | PerPlayer::PoisonedOpponents(_) | PerPlayer::Graveyard => true,
    };
    // "Creature of an opponent's choice they control" stays that opponent's (see CR 608.2b).
    let apart = |spec: &vellum_card::TargetSpec| {
        told_apart(spec.per)
            || spec.chosen_by_opponent == Some(vellum_card::OpponentsChoice::TheyControl)
                && s.opponents_of(entry.controller()).count() > 1
    };
    if target_spec(s, t, entry, c.spec).is_some_and(apart)
        && let Some(owner) = s.controller_or_owner(slot)
    {
        target.for_opponent(owner)
    } else {
        target
    }
}

/// The open question of the machine.
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let ask = |kind: DecisionKind, candidates: Candidates<L>, prompt: Prompt| Decision {
        player: c.player,
        decider: c.player,
        kind,
        candidates,
        prompt,
        about: Bitboard::EMPTY,
        filter: None,
    };
    let options = |kind, list, prompt| ask(kind, Candidates::Options(list), prompt);
    Ok(match c.step {
        CastStep::X => options(
            DecisionKind::X,
            super::super::modal::x_with_room(
                t,
                top(s),
                super::super::x_options::x_options(s, t, c)?,
            )?,
            Prompt::new(Purpose::X),
        ),
        CastStep::Phyrexian => phyrexian::decision(s, t, c)?,
        CastStep::ColorForLife => super::super::color_for_life::decision(s, t, c)?,
        CastStep::LifeForLess { color } => super::super::life_for_less::decision(s, t, c, color)?,
        CastStep::Replicate { most } => replicate::decision(s, t, c, most)?,
        CastStep::PayMoreForCounters { most, .. } => {
            super::super::pay_more_for_counters::decision(c, most)?
        }
        CastStep::Repeated { most, index } => {
            super::super::repeated::decision(s, t, c, most, index)?
        }
        CastStep::GrantedReplicate { most, left } => {
            super::super::given_replicate::decision(s, t, c, most, left)?
        }
        CastStep::GrantedReplicateLife => super::super::given_replicate::life_decision(s, t, c)?,
        CastStep::Splice => super::super::splice::decision(s, t, c)?,
        CastStep::GraveyardType if c.from == crate::state::Zone::Exile => {
            super::super::exiled::once_per_type::decision(s, t, c)?
        }
        CastStep::GraveyardType => super::super::graveyard::decision(s, t, c)?,
        CastStep::Offer => super::super::legal::granted::offer_decision(s, t, c.player),
        CastStep::TargetType => super::super::targets::chosen_type::decision(s, t, c)?,
        CastStep::Reduced if chosen_opponent::of_entry(t, top(s)) => {
            chosen_opponent::decision(s, t, c)?
        }
        CastStep::Reduced if parts::paid_card::of_entry(t, top(s)) => {
            parts::paid_card::decision(s, t, c)?
        }
        CastStep::Reduced if parts::unattach_from_source::of_entry(t, top(s)) => {
            parts::unattach_from_source::decision(s, t, c)?
        }
        CastStep::Reduced if settles_x(s, t, c) => super::super::x_from_cost::decision(s, t, c)?,
        CastStep::Reduced => super::super::reduced::decision(s, t, c)?,
        CastStep::CostChoice => super::super::cost_choice::decision(s, t, c)?,
        CastStep::SpendAnyType => super::super::one_spell::decision(s, c)?,
        CastStep::Gift => super::super::gift::decision(s, c)?,
        CastStep::AssistHelper => assist::helper_decision(s, t, c)?,
        CastStep::AssistPay(helper) => assist::pay_decision(s, t, c, helper)?,
        CastStep::TargetChooser => super::super::targets::chooser::decision(s, t, c)?,
        CastStep::OpponentTarget(chooser) => {
            let theirs = super::super::targets::chooser::asked(c, chooser);
            return decision(s, t, sink, &theirs);
        }
        CastStep::Modes(picks) => super::super::modal::decision(s, t, c, picks)?,
        CastStep::ModeChooser => super::super::modal::by_opponent::which(s, c)?,
        CastStep::OpponentMode(chooser) => {
            let asked = super::super::modal::decision(s, t, c, vellum_card::ModePicks::default())?;
            Decision {
                player: chooser,
                decider: chooser,
                ..asked
            }
        }
        CastStep::TargetCount => {
            use super::super::targets::{different, restricted};
            let spec = target_spec(s, t, top(s), c.spec).expect("the pending target spec");
            let (options, limit) = options_with_limit(s, t, c);
            let most = match spec.different {
                Some(quality) => different::most(s, t, options, quality),
                None if restricted::restricts(spec) => restricted::most(s, spec, options),
                None => options.count(s),
            };
            divide::target_count_decision(s, t, c, spec, most.min(limit))?
        }
        // The targets of one spec are one prompt, which says how many are still to choose.
        // A spec that can choose players lists them as options, by seat, which a `Choice`
        // counts in, and then any objects it can also choose, in the candidate order. One
        // that chooses abilities on the stack lists them as options too.
        CastStep::Target { left } => ask(
            DecisionKind::Target,
            target_candidates(s, t, c)?,
            Prompt::new(Purpose::Target).most(u16::from(left)),
        ),
        CastStep::Divide {
            place,
            remaining,
            most,
        } => return divide::decision(s, t, top(s), c.player, place, remaining, most),
        CastStep::DivideTotal { place, most } => {
            return divide::total_decision(top(s), c.player, place, most);
        }
        CastStep::Plan | CastStep::PlanAfterMana { .. }
            if super::super::outlets::beside_plans(s, t, c.player) =>
        {
            super::super::outlets::plan_decision(s, t, sink, c)?
        }
        CastStep::Plan | CastStep::PlanAfterMana { .. } => {
            let entry = top(s);
            let cost = total_cost(s, t, entry, c)?;
            let mut matched = cost;
            let plans = mana_payment::plans(s, t, sink, c, &mut matched, false)?;
            let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
            for i in 0..plans.len() {
                list.push(Opt::Plan(index::<L>(i)))?;
            }
            let plan = Prompt::new(Purpose::Mana)
                .cost(cost.prompt_cost())
                .part(Part::Plan);
            options(DecisionKind::PaymentPlan, list, plan)
        }
        CastStep::Manual { remaining } => mana_payment::manual_decision(s, t, c, remaining)?,
        CastStep::Objects(_) => parts::decision(s, t, c)?,
        CastStep::ArrangeBottom { cards, .. } => parts::arrange_bottom_decision(s, c, cards),
        CastStep::Outlet {
            slot,
            ability,
            paid,
            payment,
        } => super::super::outlets::outlet_decision(s, t, c, slot, ability, paid, payment)?,
    })
}

/// Whether [`CastStep::Reduced`] asks for the permanent that settles X: of an activated ability,
/// or of a spell whose additional cost says it.
fn settles_x<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> bool {
    c.kind == CastKind::Activation
        || t.can(Capability::XTargets) && super::super::x_from_cost::of_entry(t, top(s))
}

/// Announces the chosen option or object as the next target of the pending spec.
pub(crate) fn announce_chosen<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let target = match (option, object) {
        (Some(Opt::Player(player)), _) => Target::player(c.spec, player),
        (Some(Opt::Ability(place)), _) => {
            let place = s.peel_stack_entry(place.into())?;
            Target::ability(c.spec, place)
        }
        (Some(Opt::Object(slot)), _) | (_, Some(slot)) => {
            let slot = crate::objects::copy::peel_spell_copy(s, t, sink, slot)?;
            chosen_for_player(s, t, c, Target::object(c.spec, s.object_ref(slot)), slot)
        }
        _ => unreachable!("a target"),
    };
    s.announce_target(target)
}

/// Applies an answer to the machine's question: an option, or an object for a target.
pub(crate) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let num = |msg| match option {
        Some(Opt::Number(n)) => n.to_u8_saturating(),
        _ => unreachable!("{msg}"),
    };
    // An opponent's choice of the one target is answered as any target is.
    if let CastStep::OpponentTarget(_) = c.step {
        c.step = CastStep::Target { left: 1 };
    }
    match c.step {
        CastStep::X => {
            let Some(Opt::Number(x)) = option else {
                unreachable!("an X answer");
            };
            s.announce_x(x);
            if t.can(Capability::PlayerCounters) {
                super::super::counters_for_mana::announced(s, t, x.to_u64());
            }
            super::super::costs::apply_free_x(s, t, &mut c, x);
            super::super::costs::lock_reduction(s, t, &mut c)?;
            c.step = if c.pays_nothing() {
                CastStep::TargetCount
            } else {
                phyrexian::after_x(s, t, top(s), c.free())
            };
            settle_optional_payment(s, t, &mut c)?;
        }
        CastStep::Phyrexian => {
            c = c.with_phyrexian_life(num("Phyrexian life"));
            c.step = replicate::after_phyrexian(s, t, top(s));
            super::super::costs::lock_reduction(s, t, &mut c)?;
            settle_optional_payment(s, t, &mut c)?;
        }
        CastStep::ColorForLife => {
            let symbols = num("symbols paid with life");
            super::super::color_for_life::answer(s, t, &mut c, symbols);
            return pay_total(s, t, sink, c);
        }
        CastStep::LifeForLess { color } => {
            let times = num("payments of life");
            if super::super::life_for_less::answer(s, t, &mut c, color, times)? {
                return Ok(());
            }
            return pay_total(s, t, sink, c);
        }
        CastStep::Replicate { .. } => {
            let Some(Opt::Number(count)) = option else {
                unreachable!("a replicate count");
            };
            c.replicates = count;
            c.step = super::super::given_replicate::after_printed(s, t, top(s));
            settle_optional_payment(s, t, &mut c)?;
        }
        CastStep::PayMoreForCounters { counter, left, .. } => {
            let Some(Opt::Number(count)) = option else {
                unreachable!("a paid counter count");
            };
            super::super::pay_more_for_counters::answer(s, t, &mut c, count, counter, left)?;
        }
        CastStep::Repeated { index, .. } => {
            let Some(Opt::Number(count)) = option else {
                unreachable!("a number of payments");
            };
            super::super::repeated::answer(s, t, &mut c, count, index)?;
        }
        CastStep::GrantedReplicate { left, .. } => {
            let Some(Opt::Number(count)) = option else {
                unreachable!("a granted replicate count");
            };
            super::super::given_replicate::answer(s, t, &mut c, count, left)?;
        }
        CastStep::GrantedReplicateLife => {
            let symbols = num("repeated symbols paid with life");
            super::super::given_replicate::answer_life(s, t, &mut c, symbols)?;
        }
        CastStep::GraveyardType => {
            if c.from == crate::state::Zone::Exile {
                super::super::exiled::once_per_type::choose(s, num("a card type"))?;
            } else {
                super::super::graveyard::choose(s, num("a card type"))?;
            }
            c.step = announcing(s, t, c.free());
            begin_announcing(s, t, sink, &mut c)?;
        }
        CastStep::Offer => {
            let maker = object.expect("a permanent that offers the cost");
            super::super::legal::granted::choose_offer(s, t, sink, c.player, maker)?;
            c.step = announcing(s, t, c.free());
            after_offer(s, t, &mut c)?;
        }
        CastStep::TargetType => {
            super::super::targets::chosen_type::choose(s, num("a creature type"))?;
            c.step = CastStep::TargetCount;
        }
        // One card spliced at a time, until none is left to splice or the player is done.
        CastStep::Splice => {
            if !super::super::splice::choose(s, t, sink, &c, option, object)?
                || !super::super::splice::asks(s, t, &c)?
            {
                c.step = announcing(s, t, c.free());
                settle_optional_payment(s, t, &mut c)?;
            }
        }
        CastStep::Reduced if chosen_opponent::of_entry(t, top(s)) => {
            chosen_opponent::choose(s, t, &mut c, option)?;
        }
        CastStep::Reduced if parts::paid_card::of_entry(t, top(s)) => {
            parts::paid_card::choose(s, t, &mut c, option, object)?;
        }
        CastStep::Reduced if parts::unattach_from_source::of_entry(t, top(s)) => {
            parts::unattach_from_source::choose(s, t, &mut c, option, object)?;
        }
        CastStep::Reduced if settles_x(s, t, &c) => {
            super::super::x_from_cost::choose(s, t, option, object)?;
            super::super::costs::lock_reduction(s, t, &mut c)?;
            c.step = phyrexian::after_x(s, t, top(s), c.free());
            settle_optional_payment(s, t, &mut c)?;
        }
        CastStep::Reduced => {
            let more = super::super::reduced::choose(s, t, sink, &mut c, option, object)?;
            if more && super::super::reduced::ask(s, t, &c) {
                return Ok(());
            }
            return pay_total(s, t, sink, c);
        }
        CastStep::Gift => {
            super::super::gift::choose(s, option)?;
            c.step = announcing(s, t, c.free());
            splice_or_announce(s, t, &mut c)?;
        }
        CastStep::AssistHelper => return assist::choose_helper(s, t, sink, c, option),
        CastStep::AssistPay(helper) => {
            return assist::choose_amount(s, t, sink, c, helper, option);
        }
        CastStep::TargetChooser => super::super::targets::chooser::choose(&mut c, option),
        CastStep::OpponentTarget(_) => unreachable!("answered as a target"),
        CastStep::ModeChooser => super::super::modal::by_opponent::choose(&mut c, option),
        CastStep::CostChoice => return super::super::cost_choice::perform(s, t, sink, c, option),
        CastStep::SpendAnyType => {
            super::super::one_spell::answer(s, t, &mut c, option);
            return pay_total(s, t, sink, c);
        }
        CastStep::Modes(_) | CastStep::OpponentMode(_) => {
            let picks = if let CastStep::Modes(picks) = c.step {
                picks
            } else {
                vellum_card::ModePicks::default()
            };
            let x = super::super::costs::announces_x(t, top(s), c.free() || c.pays_nothing())
                && !super::super::modal::chosen_after_x(t, top(s));
            c.step = if let CastStep::OpponentMode(chooser) = c.step {
                super::super::modal::by_opponent::answer(s, t, chooser, option, x)?
            } else {
                super::super::modal::answer(s, t, &c, picks, option, x)?
            };
            if !matches!(c.step, CastStep::Modes(_)) {
                parts::escalate::set_apart(s, t, sink)?;
            }
            // See CR 603.3c: "If no mode is chosen, the ability is removed from the stack."
            if c.triggered() && c.step == CastStep::TargetCount && s.entry_modes(top(s)).is_empty()
            {
                s.settle_question();
                super::super::targets::remove_unannounced(s, sink);
                return Ok(());
            }
        }
        CastStep::TargetCount => {
            c.step = CastStep::Target {
                left: num("target count"),
            }
        }
        CastStep::Target { left } => {
            announce_chosen(s, t, sink, &c, option, object)?;
            c.step = CastStep::Target { left: left - 1 };
        }
        CastStep::Divide {
            place, remaining, ..
        } => return divide::announce(s, t, sink, c, place, remaining, option),
        CastStep::DivideTotal { place, .. } => {
            return divide::total_chosen(s, t, sink, c, place, option);
        }
        CastStep::Plan | CastStep::PlanAfterMana { .. }
            if !matches!(option, Some(Opt::Plan(_))) =>
        {
            let option = option.expect("an answer to a payment");
            return super::super::outlets::take(s, t, sink, c, option, false);
        }
        CastStep::Plan | CastStep::PlanAfterMana { .. } => {
            let Some(Opt::Plan(i)) = option else {
                unreachable!("a payment plan");
            };
            return OpenPlans::find(s, t, sink, &c)?.pay(s, t, sink, c, i.into());
        }
        CastStep::Objects(_) => return parts::perform(s, t, sink, c, option, object),
        CastStep::ArrangeBottom { part, cards } => {
            return parts::perform_arrange_bottom(s, t, sink, c, part, cards, object);
        }
        CastStep::Outlet {
            slot,
            ability,
            paid,
            payment,
        } => {
            return super::super::outlets::perform_outlet(
                s, t, sink, c, slot, ability, paid, payment, option, object,
            );
        }
        CastStep::Manual { remaining } => {
            return mana_payment::perform_manual(
                s,
                t,
                sink,
                c,
                remaining,
                option.expect("a manual payment"),
            );
        }
    }
    advance(s, t, sink, c)
}
