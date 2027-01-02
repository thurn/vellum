//! The steps of casting a spell (CR 601.2a to 601.2i) and activating an ability (CR 602.2a), in
//! order: announce, targets, pay, and the spell becomes cast.
//!
//! Implements: CR 702.37c, CR 708.4

use crate::card::{FaceIx, SpecIx, TargetSpec};
use crate::continuous::ability_cost_part;
use crate::fixed::Full;
use crate::keywords::flashback;
use crate::layout::{Layout, Number as _, UnsignedNumber as _};
use crate::mana;
use crate::profile::Payment;
use crate::replacement::event::{self, Event, EventKind, Sink};
use crate::state::{
    CastKind, CastStep, Casting, Memo, Pending, StackEntry, StackItem, State, Zone,
};
use crate::table::{Capability, GameTable};

use super::activation_payment;
use super::commander;
use super::costs::{spent_by_entry, total_cost, x_range_start};
use super::divide;
use super::exiled;
use super::graveyard;
use super::mana_payment;
use super::parts;
use super::phyrexian;
use super::replicate;
use super::spent;
use super::targets::{Itself, chosen_type, paid, target_options};

mod activate;
pub(in crate::casting) use activate::defender_of;
mod counts;
mod coverage;
mod propose;
mod question;
use super::targeted::{asks_crime, top_announced, top_crime};
pub(crate) use activate::begin_activate;
pub(super) use activate::granter;
use counts::count_spell;
pub(crate) use counts::{cast_before, from_elsewhere, instants_and_sorceries_before, note_played};
use coverage::{hit_casting_options, hit_graveyard_cast_coverage};
pub(crate) use propose::begin_cast;
pub(super) use question::chosen_for_player;
pub(crate) use question::{announce_chosen, decision, perform};

/// Turns to the first thing the spell's caster announces, once it is settled what lets them cast
/// it: whose once-a-turn offer the spell uses up, if several permanents give one
/// ([`CastStep::Offer`]), and then the rest ([`after_offer`]).
#[inline]
pub(super) fn begin_announcing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    if t.can(Capability::KeyedCostRule) && super::legal::granted::asks_offer(s, t, sink, c.player)?
    {
        c.step = CastStep::Offer;
        return Ok(());
    }
    after_offer(s, t, c)
}

/// Turns to the first thing announced once no offer is left to choose: `c` is at the first step of announcing the spell ([`announcing`]), and a gift's opponent is
/// chosen before that.
#[inline]
pub(super) fn after_offer<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    if t.can(Capability::CastResolutionTriggers) && super::gift::asks(s, t) {
        c.step = CastStep::Gift;
        Ok(())
    } else {
        splice_or_announce(s, t, c)
    }
}

/// Goes on from the choice of a gift's opponent, if there was one: `c` is at the first step of
/// announcing the spell ([`announcing`]). Cards are spliced onto the spell as it is announced,
/// before its modes and targets (see CR 601.2b): "If the player wishes to splice any cards onto
/// the spell (see rule 702.47), they reveal those cards in their hand."
fn splice_or_announce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    if t.can(Capability::Splice) && super::splice::asks(s, t, c)? {
        c.step = CastStep::Splice;
        Ok(())
    } else {
        settle_optional_payment(s, t, c)
    }
}

/// The first step of announcing the spell on top of the stack, cast without paying its mana
/// cost if `free`: its X, or after it.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn announcing<L: Layout>(s: &State<L>, t: &GameTable, free: bool) -> CastStep<L> {
    let entry = top(s);
    let def_face = t.def(entry.card()).face(entry.face());
    if t.can(Capability::XTargets) && super::x_from_cost::of_entry(t, entry) {
        CastStep::Reduced
    } else if x_range_start(def_face, entry.costs(), t.keyed_grants(), free).is_some() {
        super::modal::before_x(t, entry)
    } else {
        phyrexian::after_x(s, t, entry, free)
    }
}

/// Whether the spell or ability being cast, the top of the stack, has an X that its
/// controller has yet to announce. Until then it has no X, which is not the same as an X of 0.
///
/// [CR 601.2b](https://yawgatog.com/resources/magic-rules/#R6012b): "If the spell has a
/// variable cost that will be paid as it's being cast (such as an {X} in its mana cost; see rule
/// 107.3), the player announces the value of that variable."
#[must_use]
pub fn x_unannounced<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let Pending::Casting(c) = s.pending() else {
        return false;
    };
    let entry = top(s);
    let announces = || super::costs::announces_x(t, entry, c.free());
    match c.step {
        CastStep::X => true,
        // A gift's opponent and spliced cards come first (see CR 601.2b).
        CastStep::GraveyardType | CastStep::Offer | CastStep::Gift | CastStep::Splice => {
            announces()
        }
        // Modes come before X, unless X says how many there are (see [`super::modal::before_x`]).
        CastStep::Modes(_) | CastStep::ModeChooser | CastStep::OpponentMode(_) => {
            announces() && super::modal::definition(t, entry).is_some_and(|modal| !modal.choose.x)
        }
        // An X that a chosen object settles.
        CastStep::Reduced => t.can(Capability::XTargets) && super::x_from_cost::of_entry(t, entry),
        CastStep::Phyrexian
        | CastStep::ColorForLife
        | CastStep::LifeForLess { .. }
        | CastStep::TargetCount
        | CastStep::TargetChooser
        | CastStep::OpponentTarget(_)
        | CastStep::Target { .. }
        | CastStep::Plan
        | CastStep::Manual { .. }
        | CastStep::Objects(_)
        | CastStep::ArrangeBottom { .. }
        | CastStep::Outlet { .. }
        | CastStep::Divide { .. }
        | CastStep::DivideTotal { .. }
        | CastStep::Replicate { .. }
        | CastStep::PayMoreForCounters { .. }
        | CastStep::Repeated { .. }
        | CastStep::GrantedReplicate { .. }
        | CastStep::TargetType
        | CastStep::CostChoice
        | CastStep::SpendAnyType
        | CastStep::PlanAfterMana { .. }
        | CastStep::GrantedReplicateLife
        | CastStep::AssistHelper
        | CastStep::AssistPay(_) => false,
    }
}

/// Advances past a payment choice when it has only one answer.
#[inline]
pub(super) fn settle_optional_payment<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    match c.step {
        CastStep::Phyrexian => phyrexian::settle(s, t, c),
        CastStep::Replicate { .. } => replicate::settle(s, t, c),
        CastStep::PayMoreForCounters { counter, left, .. } => {
            super::pay_more_for_counters::settle(s, t, c, counter, left)
        }
        CastStep::Repeated { index, .. } => super::repeated::settle(s, t, c, index),
        CastStep::GrantedReplicate { left, .. } => super::given_replicate::settle(s, t, c, left),
        CastStep::X
        | CastStep::GrantedReplicateLife
        | CastStep::ColorForLife
        | CastStep::LifeForLess { .. }
        | CastStep::TargetCount
        | CastStep::Target { .. }
        | CastStep::Plan
        | CastStep::PlanAfterMana { .. }
        | CastStep::Manual { .. }
        | CastStep::Objects(_)
        | CastStep::ArrangeBottom { .. }
        | CastStep::Outlet { .. }
        | CastStep::Modes(_)
        | CastStep::Divide { .. }
        | CastStep::DivideTotal { .. }
        | CastStep::Splice
        | CastStep::GraveyardType
        | CastStep::Offer
        | CastStep::TargetType
        | CastStep::TargetChooser
        | CastStep::OpponentTarget(_)
        | CastStep::ModeChooser
        | CastStep::OpponentMode(_)
        | CastStep::Reduced
        | CastStep::SpendAnyType
        | CastStep::CostChoice
        | CastStep::AssistHelper
        | CastStep::AssistPay(_)
        | CastStep::Gift => Ok(()),
    }
}

/// The entry of the spell or ability being cast, the top of the stack. Callers borrow it
/// rather than copy it: casting asks for it at every step, and the derived `Clone` of the
/// generic [`StackEntry`] copies field by field.
pub(super) fn top<L: Layout>(s: &State<L>) -> &StackEntry<L> {
    s.stack().last().expect("the spell or ability being cast")
}

/// The target specs of the spell or ability being cast.
pub(crate) fn target_spec<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: SpecIx,
) -> Option<&'static TargetSpec> {
    let own = match entry.ability_in(t)?.targets_or_modes() {
        Ok(specs) => specs.get(spec.index()),
        Err(modal) => super::modal::target(s, modal, entry, spec),
    };
    // The targets of the cards spliced onto a spell follow its own (see CR 702.47d).
    if own.is_none() && t.can(Capability::Splice) {
        return super::splice::target_spec(s, t, entry, spec);
    }
    own
}

/// How many targets a specification with a set number of them asks for: that
/// number, or as many as there are to choose when the board has fewer.
///
/// CR 601.2c: "The player announces their choice of an appropriate object or
/// player for each target the spell requires."
fn targets_left<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>, spec: &TargetSpec) -> u8 {
    let entry = top(s);
    let x = entry.x.to_u8_saturating();
    let fixed = super::targets::restricted::fixed(s, spec, entry.controller(), x);
    super::targets::restricted::reachable(s, spec, fixed, || target_options(s, t, c))
}

/// Moves the machine on to its next question, or finishes.
pub(super) fn advance<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
    super::modal::by_opponent::hand_over(s, t, &mut c);
    loop {
        match c.step {
            // An entwined spell chooses every mode without being asked.
            CastStep::Modes(picks)
                if picks.is_empty()
                    && !top(s).costs().is_empty()
                    && super::modal::entwined(t, top(s)) =>
            {
                let x = super::costs::announces_x(t, top(s), c.free());
                c.step = super::modal::choose_all(s, t, x)?;
            }
            CastStep::X
            | CastStep::Phyrexian
            | CastStep::ColorForLife
            | CastStep::LifeForLess { .. }
            | CastStep::Replicate { .. }
            | CastStep::PayMoreForCounters { .. }
            | CastStep::Repeated { .. }
            | CastStep::GrantedReplicate { .. }
            | CastStep::GrantedReplicateLife
            | CastStep::Modes(_)
            | CastStep::Divide { .. }
            | CastStep::DivideTotal { .. }
            | CastStep::Plan
            | CastStep::PlanAfterMana { .. }
            | CastStep::Manual { .. }
            | CastStep::Objects(_)
            | CastStep::ArrangeBottom { .. }
            | CastStep::Outlet { .. }
            | CastStep::Splice
            | CastStep::GraveyardType
            | CastStep::Offer
            | CastStep::TargetType
            | CastStep::TargetChooser
            | CastStep::OpponentTarget(_)
            | CastStep::ModeChooser
            | CastStep::OpponentMode(_)
            | CastStep::Reduced
            | CastStep::SpendAnyType
            | CastStep::CostChoice
            | CastStep::AssistHelper
            | CastStep::AssistPay(_)
            | CastStep::Gift => {
                break;
            }
            CastStep::TargetCount | CastStep::Target { .. } => {
                let entry = top(s);
                let Some(spec) = target_spec(s, t, entry, c.spec) else {
                    if t.can(Capability::DividesDamage)
                        && let Some(step) = divide::first(s, t, entry, 0)?
                    {
                        c.step = step;
                        break;
                    }
                    return finish_announcing(s, t, sink, c);
                };
                // A target the spell has only if a cost was paid, which was not.
                if !paid::applies(s, t, spec, || Itself::top(entry)) {
                    c.spec = c.spec.next();
                    continue;
                }
                if c.step == CastStep::TargetCount
                    && let Some(left) = replicate::kicked_targets(spec, c.replicates.to_u64())
                        .or_else(|| super::repeated::paid_targets(s, entry, spec))
                {
                    c.step = CastStep::Target { left };
                }
                if spec.chosen_by_opponent.is_some() && c.step == CastStep::TargetCount {
                    super::targets::chooser::hand_over(s, t, &mut c);
                    if c.step != CastStep::TargetCount {
                        break;
                    }
                }
                if c.step == CastStep::TargetCount {
                    if chosen_type::asks(s, t, entry, spec) {
                        c.step = CastStep::TargetType;
                        break;
                    }
                    // CR 601.2c: "If the spell has a variable number of targets, the player
                    // announces how many targets they will choose before they announce those
                    // targets."
                    if spec.optional {
                        break;
                    }
                    c.step = CastStep::Target {
                        left: targets_left(s, t, &c, spec),
                    };
                }
                if let CastStep::Target { left: 1.. } = c.step {
                    if !spec.random {
                        break;
                    }
                    if !super::targets::random::announce(s, t, sink, &mut c)? {
                        return Ok(());
                    }
                    continue;
                }
                c.spec = c.spec.next();
                c.step = CastStep::TargetCount;
            }
        }
    }
    s.ask(Pending::Casting(c));
    Ok(())
}

/// Finishes the announcement before payment, or puts a fully announced trigger on the stack
/// (see CR 601.2d and see CR 603.3d).
#[inline]
pub(super) fn finish_announcing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
) -> Result<(), Full> {
    if t.can(Capability::DividesDamage) {
        divide::keep(s, t)?;
    }
    if !c.triggered() {
        let mut c = c;
        // No target is left to draw, so an activation is not undone any more.
        if c.kind == CastKind::Activation {
            s.forget_before_cast();
        }
        if super::targets::costs::priced(t) {
            super::targets::evidence::lock_in(s, t)?;
        }
        if c.kind == CastKind::Activation && t.can(Capability::AbilityCostReduction) {
            super::costs::lock_aimed_reduction(s, t, &mut c)?;
        }
        if super::targets::costs::priced(t) {
            c.target_life = super::targets::costs::life_added(s, t, &c)?;
        }
        return begin_payment(s, t, sink, c);
    }
    // Putting a triggered ability on the stack does not give its controller priority:
    // "Then the player who would have received priority does so" (see CR 117.5).
    debug_assert_eq!(s.turn().passes(), 0);
    let event = ability_event(top(s));
    s.commit_cast_raised();
    s.settle_question();
    sink.push(event);
    sink.read_through(|| s.entry_words(top(s)));
    if t.listens_anywhere().hears(EventKind::Targeted) {
        top_announced(s, t)?;
    }
    if asks_crime(t) {
        top_crime(s, t, sink)?;
    }
    Ok(())
}

/// Turns to paying the total cost, once everything is announced: an ability's parts that are
/// not mana and then its mana, or a spell's mana, with any cards delve exiles for it, and
/// then its parts ([`parts::pay`] says why in that order).
///
/// [CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h): "The player pays the
/// total cost."
pub(super) fn begin_payment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
    // A choice of costs is made before the total cost is found (see CR 601.2b).
    if super::cost_choice::pending(s, t, &c) && !super::cost_choice::settle(s, t, &mut c)? {
        return Ok(());
    }
    choice_made(s, t, sink, c)
}

/// [`begin_payment`] once any choice of costs ([`CastStep::CostChoice`]) is made.
pub(super) fn choice_made<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
) -> Result<(), Full> {
    // An emerge or harmonize cost's permanent is chosen before the total cost is found (see
    // CR 702.119c and see CR 702.180b).
    if t.can(Capability::UsesPermanentToCast) && super::reduced::ask(s, t, &c) {
        return Ok(());
    }
    pay_total(s, t, sink, c)
}

/// [`begin_payment`] once every choice of cost is made.
pub(super) fn pay_total<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
    if super::one_spell::asks(s, t, &mut c)? {
        return Ok(());
    }
    if t.can(Capability::Phyrexian)
        && (super::life_for_less::asks(s, t, &mut c)? || super::color_for_life::asks(s, t, &mut c)?)
    {
        return Ok(());
    }
    if t.can(Capability::UsesPermanentToCast) {
        parts::half_up::lock_in(s, t)?;
        if c.kind != CastKind::Activation {
            super::added_part::lock_in(s, t)?;
        }
    }
    if c.kind == CastKind::Activation {
        return if parts::mana_before_parts(s, t) {
            parts::pay_substitutes(s, t, sink, c)
        } else {
            parts::pay(s, t, sink, c, 0)
        };
    }
    if super::assist::asks(s, t, &c)? {
        return Ok(());
    }
    pay_spell(s, t, sink, c)
}

/// [`pay_total`] of a spell with assist, once another player has paid for it or nobody helps.
pub(super) fn pay_beside_assist<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
    c.step = CastStep::Plan;
    pay_spell(s, t, sink, c)
}

/// Pays a spell's total cost, which its caster pays or what another player left of it.
#[inline]
fn pay_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
) -> Result<(), Full> {
    s.forget_before_cast();
    // A game whose cards have no delve, convoke or improvise pays a spell's mana alone.
    if t.can(Capability::PaysWithObjects) {
        return parts::pay_substitutes(s, t, sink, c);
    }
    pay_mana(s, t, sink, c)
}

/// Pays the mana of the total cost by plan. At priority, the manual profile instead pays
/// one source at a time. A cast during resolution uses the solver even under that profile,
/// so it can pay within the enclosing transaction.
pub(super) fn pay_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let cost = total_cost(s, t, entry, &c)?;
    if cost.is_zero() {
        if cfg!(debug_assertions) && parts::forbids_mana(t, entry) {
            parts::hit_spending_prohibition(t, entry);
        }
        return after_mana(s, t, sink, c);
    }
    debug_assert!(
        !parts::forbids_mana(t, entry),
        "this spell may spend only zero mana"
    );
    match s.profile().payment {
        Payment::Manual if !c.resolving() => {
            c.step = CastStep::Manual { remaining: cost };
            s.ask(Pending::Casting(c));
            Ok(())
        }
        payment @ (Payment::Manual | Payment::KeepMostPayable | Payment::Greedy) => {
            if super::outlets::beside_plans(s, t, c.player) {
                return super::outlets::pay_mana(s, t, sink, c, cost, payment);
            }
            let mut matched = cost;
            let greedy = payment == Payment::Greedy;
            let mut plans = mana_payment::plans(s, t, sink, &c, &mut matched, greedy)?;
            if plans.is_empty() && activation_payment::float_for_untaps(s, t, sink, &c, cost)? {
                matched = cost;
                plans = mana_payment::plans(s, t, sink, &c, &mut matched, greedy)?;
            }
            // An offered spell is payable: with no plan it would be cast for nothing, so stop.
            assert!(!plans.is_empty(), "a spell offered is payable");
            if plans.len() > 1 || crate::turn::stops::asks_payment(s, c.player) {
                ask_plan(s, c);
                return Ok(());
            }
            if let Some(plan) = plans.get(0) {
                let paying = super::owed::paying(s, t, &c);
                let exclude = spent_by_entry(s, t, top(s));
                let spent = mana::pay(s, t, sink, c.player, matched, exclude, plan, paying)?;
                spent::record(s, t, sink, &c, spent)?;
            }
            after_mana(s, t, sink, c)
        }
    }
}

/// A plan chosen after a mana ability must still pay the cost from before that ability
/// (see CR 601.2f), even if the ability sacrificed the last outlet.
pub(super) fn ask_plan<L: Layout>(s: &mut State<L>, mut c: Casting<L>) {
    if !matches!(c.step, CastStep::PlanAfterMana { .. }) {
        c.step = CastStep::Plan;
    }
    s.ask(Pending::Casting(c));
}

/// Mana production and spending have completed before a spell's caster chooses the objects
/// its other parts take.
/// [CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g): "Mana abilities must be
/// activated before costs are paid." CR 601.2h permits spending that mana before exiling
/// cards; it does not permit activating mana abilities after paying the exile cost. Keeping
/// the unfinished cast pending also keeps session cancellation valid.
pub(super) fn after_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
) -> Result<(), Full> {
    if c.assisting().is_some() {
        return super::assist::paid(s, t, sink, c);
    }
    super::convoke::paid(s, t);
    if c.added_parts() > 0 {
        super::added_part::pay(s, t, sink, &c)?;
    }
    match c.kind {
        CastKind::Spell(_) => {
            if t.can(Capability::UsesPermanentToCast) && ability_cost_part::possible(t) {
                super::added_part::pay_for_spell(s, t, sink)?;
            }
            parts::escalate::pay_spell(s, t, sink, c)
        }
        CastKind::Activation if parts::mana_before_parts(s, t) => parts::pay(s, t, sink, c, 0),
        CastKind::Activation => {
            parts::pay_removing_source(s, t, sink)?;
            finish(s, t, sink, c)
        }
        CastKind::Trigger => unreachable!("triggers finish in finish_announcing"),
    }
}

/// The spell becomes cast, or the ability activated.
///
/// [CR 601.2i](https://yawgatog.com/resources/magic-rules/#R6012i): "Any abilities that
/// trigger when a spell is cast or put onto the stack trigger at this time. If the spell's
/// controller had priority before casting it, they get priority." see CR 608.2g: after a spell
/// cast during a resolution, "no player receives priority". The enclosing resolution
/// continues and gives priority when it finishes (see CR 117.3b).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b), one thing that happens as it is after another"
)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
) -> Result<(), Full> {
    debug_assert!(!c.triggered(), "triggers finish in finish_announcing");
    s.commit_cast_raised();
    s.settle_question();
    s.end_event();
    let paid = s.take_payment_marks(t, c.player);
    if !c.resolving() {
        // Another player may have chosen a triggered ability's targets.
        let player = match c.kind {
            CastKind::Trigger => top(s).controller(),
            CastKind::Spell(_) | CastKind::Activation => c.player,
        };
        s.give_priority(player);
    }
    // First, since a spell counted below as a kicked one may have multikicker.
    if c.kind != CastKind::Activation && !c.replicates.is_zero() {
        replicate::record_paid(s, t, sink, c.replicates)?;
    }
    // The spell is counted as it becomes cast, before its cast triggers anything (CR 601.2i),
    // so an ability that triggers on the cast and counts the spells cast this turn counts it.
    if t.can(Capability::TracksSpellCasts) {
        count_spell(s, t, sink, c.from)?;
    }
    exiled::commit_spell(s, t, sink, c.player, c.from)?;
    if t.can_either(Capability::PlayedFromElsewhere, Capability::PlayedFromExile)
        && let Some(spell) = top(s).object().filter(|_| top(s).spell().is_some())
    {
        counts::note_played(s, t, c.player, spell.slot, c.from)?;
    }
    if c.from_graveyard_permission() {
        graveyard::use_permission(s, t, sink, c.player)?;
    }
    if State::<L>::KEEPS_COMMAND_ZONE && c.from == Zone::Command {
        commander::count_cast(s, t, sink)?;
    }
    let protects_next_spell = t.can(Capability::ProtectsNextSpell);
    if protects_next_spell && let Some(spell) = top(s).spell().and_then(|spell| s.spell(spell)) {
        crate::interpret::protect_next_spell(s, t, c.player, spell, c.from)?;
    }
    // A token that becomes cast is a copy of a card (see CR 707.12), not a copy of a spell,
    // which "isn't cast" (see CR 707.10) and never comes through here. Being a token does not
    // say which, so the cast copy remembers that it was cast.
    if t.can(Capability::RemembersCast)
        && let Some(spell) = top(s).object().filter(|_| top(s).spell().is_some())
        && s.object(spell.slot).is_token()
        && !s.was_cast(spell.slot)
    {
        s.remember(spell.slot, Memo::Cast(0))?;
    }
    let entry = top(s);
    if let StackItem::Spell {
        object: spell,
        controller,
        card,
        face,
        costs,
        ..
    } = entry.item
    {
        hit_casting_options(s, t, spell.slot, card, face, costs);
        let cast = Event::Cast {
            spell,
            controller,
            targets: entry.targets.clone(),
            x: entry.x,
            costs,
            flashback: flashback::paid(s, spell),
            from: c.from,
            replicates: c.replicates,
            assisted: super::assist::paid_for(s, t, spell.slot),
        };
        if face == FaceIx::BACK
            && let Some(source) = s.prepare_source(spell.slot)
        {
            // See CR 723.3c: "That permanent loses the prepared designation at the time the
            // spell becomes cast".
            s.unprepare(source)?;
        }
        if t.can(Capability::RemembersMana) {
            crate::mana::becomes_cast(s, t, spell);
        }
        crate::stack::trigger::exile_grants::note_cascade(s, t, sink, spell)?;
        event::settle(s, t, sink, cast)?;
        if protects_next_spell {
            crate::interpret::end_next_spell_payment_grants(s, t, controller);
        }
        // See CR 601.2b: "If the spell is modal, the player announces the mode choice".
        // An unanswered spell can leave the stack before either seat gets a view.
        if sink.records() && t.can(Capability::ModalSpells) {
            let picks = s.spell_modes(spell.slot);
            if !picks.is_empty() {
                sink.cast_modes(top(s), picks, s.entry_words(top(s)));
            }
        }
        if t.can(Capability::CastResolutionTriggers) {
            super::gift::promise(s, t)?;
            super::option_triggers::trigger_on_cast(s, t, sink)?;
        }
    } else if crate::game::special::is_special_action(s, t, entry) {
        return crate::game::special::take(s, t, sink, c.player);
    } else {
        sink.push(spent::announcement(s, t, entry, sink.records()));
        sink.read_through(|| s.entry_words(entry));
        crate::continuous::rule_change::power_up_activated(s, t)?;
        if t.listens_anywhere().hears(EventKind::Cycled) {
            super::cycled::top_cycled(s, t)?;
        }
    }
    if t.listens_anywhere().hears(EventKind::Targeted) {
        top_announced(s, t)?;
    }
    if asks_crime(t) {
        top_crime(s, t, sink)?;
    }
    if t.listens_anywhere().hears(EventKind::Acted) {
        parts::waterbent(s, t, &c)?;
        if t.can(Capability::ReadsActivationLife) {
            super::owed::record_life_paid(s, t, &c)?;
        }
        crate::stack::trigger::ability_activated(s, t)?;
        parts::sacrificed(s, t, &c)?;
        parts::foraged(s, t, &c)?;
    }
    crate::stack::trigger::paid_from(s, t, sink, c.player, paid)
}

/// The [`Event::Ability`] that says `entry`, an ability on the stack. It goes straight to the
/// sink: no trigger listens to it and it changes nothing.
pub(super) fn ability_event<L: Layout>(entry: &StackEntry<L>) -> Event<L> {
    Event::Ability {
        entry: entry.clone(),
    }
}
