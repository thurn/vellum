//! The steps of casting a spell (CR 601.2a to 601.2i) and activating an ability (CR 602.2a), in
//! order: announce, targets, pay, and the spell becomes cast.
//!
//! Implements: CR 702.37c, CR 708.4

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{FaceIx, SpecIx, TargetSpec};
use crate::continuous::rule_change;
use crate::decision::Opt;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::keywords::flashback;
use crate::layout::{Layout, Number as _, UnsignedNumber as _};
use crate::mana;
use crate::profile::Payment;
use crate::replacement::event::{self, Event, EventKind, Reason, Sink};
use crate::state::{
    CastKind, CastStep, Casting, Memo, Pending, SpellCast, StackEntry, StackItem, State, Zone,
};
use crate::table::{Capability, GameTable};

use super::any_mana::Spends;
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
use super::start::{self, Offered};
use super::targets::{Itself, chosen_type, paid, target_options};

mod activate;
pub(in crate::casting) use activate::defender_of;
mod counts;
mod coverage;
mod question;
use super::targeted::{asks_crime, top_crime, top_targeted};
pub(crate) use activate::begin_activate;
pub(super) use activate::granter;
use counts::count_spell;
pub(crate) use counts::{
    cast_before, from_elsewhere, note_played, own_instants_and_sorceries_before,
};
use coverage::{hit_casting_options, hit_graveyard_cast_coverage};
pub(crate) use question::{announce_chosen, decision, perform};

/// Hides which card the face-down spell in `slot`, just cast from `from`, is from every player
/// but its caster and those who knew the card there, `knew` (see
/// [CR 708.5](https://yawgatog.com/resources/magic-rules/#R7085)): "You can't look at
/// face-down cards in any other zone or face-down spells or permanents controlled by
/// another player." Out of line: only a face-down cast comes here.
#[cold]
#[inline(never)]
fn hide_face_down<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    from: Zone,
    knew: PlayerSet,
) {
    if from == Zone::Hand {
        s.hide_choice_from_hand(slot);
        s.look(sink, player, Bitboard::single(slot));
    } else {
        for opponent in s
            .players()
            .filter(|p| p != player && !knew.contains(p))
            .in_seat_order()
        {
            s.forget(opponent, slot);
        }
    }
}

/// Begins casting a spell: moves it to the stack and starts the machine.
///
/// [CR 601.2a](https://yawgatog.com/resources/magic-rules/#R6012a): "To propose the casting of
/// a spell, a player first moves that card ... from where it is to the stack. It becomes the
/// topmost object on the stack. ... and that player becomes its controller."
///
/// See [CR 712.8b](https://yawgatog.com/resources/magic-rules/#R7128b): "A player casting a modal
/// double-faced card ... chooses which face they are casting before putting it onto the
/// stack." See [CR 716.3b]: "While on the stack as an Adventure, the spell has only its
/// alternative characteristics."
///
/// [CR 716.3b]: https://yawgatog.com/resources/magic-rules/#R7163b
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
#[allow(clippy::too_many_lines, reason = "one step of the cast after another")]
pub(crate) fn begin_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    option: Opt<L>,
    resolving: Option<&Offered<L>>,
) -> Result<(), Full> {
    let Opt::Cast { slot, face, costs } = option else {
        unreachable!("a cast option");
    };
    let from = s.object(slot).zone();
    let (escaped, printed_flashback, own_cost) = if from == Zone::Graveyard && !costs.is_empty() {
        let cast_face = s.copiable(slot).turned(t, face).face(t);
        (
            costs.pays_escape(cast_face),
            costs.pays_printed_flashback(cast_face),
            costs.paid(cast_face, t.keyed_grants()).any(|option| {
                option.from_graveyard()
                    || super::legal::uses_self_cast_permission(cast_face, option.option_kind())
            }) || graveyard::keyed::pays(s, t, player, slot, cast_face, costs),
        )
    } else {
        (false, false, false)
    };
    // An immediate cast uses the resolving effect's permission (see CR 608.2g).
    // A cast with escape, flashback, retrace or disturb is its own way to cast the card from
    // a graveyard (see CR 702.81a, see CR 118.9a), so a flashback permission the card also has does
    // nothing to it.
    let permission = if resolving.is_none() && !own_cost {
        // One that asks for life allows only that cast, so any other is by another permission.
        start::permission(s, t, player, slot, face)
            .filter(|p| !p.terms.is_for_life() || costs.is_free())
            .map(|p| {
                if costs.is_free() && t.can(Capability::AlternativeCostRule) {
                    super::legal::free::permission_of_free_cast(s, t, player, slot, face, p)
                } else {
                    p
                }
            })
    } else {
        None
    };
    // Read payment rules from a permanent that exiled this card while it is still in exile; a
    // standing rule change on such spells applies under any permission.
    let beside = from == Zone::Exile && costs.added_way().is_some();
    let standing = resolving.is_none() && permission.is_none() && !beside;
    let spends = Spends::beginning(s, t, player, slot, face, standing);
    let counters = standing
        .then(|| exiled::counters_of_cast(s, t, player, slot, face, costs))
        .flatten();
    let less = exiled::less_of_cast(s, t, player, slot, standing);
    // The rule change that lets a player cast the top card of their library for life is about
    // the card there, so what it asks is noted before the card moves (see CR 601.2a).
    let for_life = resolving.map_or_else(
        || super::life_for_mana::chosen(s, t, player, slot, face, costs),
        |offered| offered.terms.pay_life_mana_value,
    );
    let from_top = from == Zone::Library
        && resolving.is_none()
        && permission.is_none()
        && !for_life
        && counters.is_none()
        && costs.added_way().is_none();
    let mut relied = from_top
        .then(|| super::legal::use_library_permission(s, t, player, slot, face))
        .transpose()?
        .unwrap_or_default();
    let free_from = (from, costs.is_free(), resolving.is_none(), standing);
    let card = (player, slot, face);
    let exiled_type = exiled::begin_from_exile(s, t, card, free_from, &mut relied.maker)?;
    // A card in exile that holds an effect "until this card is cast from exile" holds it as a spell.
    let held = if from == Zone::Exile && t.can(Capability::UntilCastFromExile) {
        s.held_until_cast(slot)
    } else {
        Vec::new()
    };
    // So is what the resolving effect's offer has its caster pay in counters.
    let for_counters =
        super::counters_for_mana::chosen(s, t, slot, face, resolving.map(|offered| offered.terms));
    let from_graveyard_permission = from == Zone::Graveyard
        && resolving.is_none()
        && permission.is_none()
        && !own_cost
        && !(rule_change::plays_as_held(s, t, player, slot)
            && super::legal::use_self_graveyard_permission(s, t, player, slot, face))
        && t.can(Capability::CastsFromGraveyard);
    // The rule change that lets the player cast it from there, if one does, says what more it
    // costs and how its permanent enters, so it is noted on the spell.
    let under = graveyard::to_cast_under(s, t, player, option, from_graveyard_permission);
    if cfg!(debug_assertions) {
        hit_graveyard_cast_coverage(s, t, slot, face, costs, from, escaped);
        flashback::hit_granted(s, t, slot, permission);
    }
    // CR 702.37c: "Put it onto the stack (as a face-down spell with the same characteristics)".
    // CR 708.4: "Objects that are cast face down are turned face down before they are put
    // onto the stack". The stack record carries only the public characteristics.
    // The players know which cards may be played from outside the game, but not which of them this is.
    let down = face.is_face_down().then(|| {
        if from == Zone::Outside {
            PlayerSet::default()
        } else {
            s.who_knows(slot)
        }
    });
    if from == Zone::Outside {
        if standing {
            graveyard::outside::use_permission(s, t, player, slot, face)?;
        }
        s.admit_offered(t, slot);
    }
    // The player who casts a card from a shared library or graveyard takes it.
    crate::stack::trigger::played_exiled_with(s, t, player, slot)?;
    event::move_one_by(s, t, sink, player, slot, Zone::Stack, Reason::Cast)?;
    let card = if let Some(knew) = down {
        hide_face_down(s, sink, player, slot, from, knew);
        t.face_down_copy::<L>()
    } else {
        s.definition(slot).record(t).0
    };
    let spell = s
        .spell(s.object_ref(slot))
        .expect("a card just put on the stack");
    s.become_spell(spell, face, player);
    if face == FaceIx::BACK && s.object(slot).is_token() {
        s.set_prepare_spell_owner(spell, player);
    }
    s.put_on_stack(
        sink,
        StackEntry::new(StackItem::Spell {
            object: spell.into(),
            controller: player,
            card,
            face,
            costs,
            paid: None,
        }),
    )?;
    parts::kept::set_apart_for_top(s, t, sink)?;
    super::stack::remember_cast_from(s, t, spell, face, card, from)?;
    if let Some(permission) = permission {
        start::begin_on_spell(s, spell, permission)?;
    }
    // An effect that offers several casts as it resolves withdraws the rest once they are over.
    if from == Zone::Outside && resolving.is_none() {
        s.withdraw_offered()?;
    }
    if let Some(offered) = resolving {
        offered.begin_on_spell(s, t, spell, face)?;
    }
    spends.begin_on_spell(s, spell, card)?;
    exiled::begin_on_spell(s, spell, card, counters, less)?;
    let asks_exiled_type = exiled::once_per_type::begin(s, spell, card, exiled_type)?;
    super::legal::begin_under(s, t, player, relied, spell)?;
    let uses_later = graveyard::begin(
        s,
        t,
        player,
        spell,
        card,
        (under, from_graveyard_permission),
    )?;
    if from == Zone::Graveyard
        && let Some(way) = costs.added_way()
    {
        graveyard::begin_added(s, t, player, spell, card, way)?;
    }
    s.hold_again(spell.slot(), &held)?;
    if for_life {
        super::life_for_mana::begin(s, spell)?;
    }
    if let Some(counters) = for_counters {
        super::counters_for_mana::begin(s, spell, counters)?;
    }
    if printed_flashback {
        flashback::begin_printed(s, spell, top(s).card())?;
    } else if own_cost {
        super::stack::begin_graveyard_cast(s, t, spell, top(s).card(), face, costs)?;
    }
    // A permission's "without paying its mana cost" is an alternative cost (see CR 118.9), and
    // so is the one a rule change gives ([`Castings::FREE`]) and paying counters for the
    // spell's mana value.
    let free = resolving.is_some_and(Offered::waives_mana_cost)
        || permission.is_some_and(|p| p.terms.waives_mana_cost())
        || costs.is_free();
    let kind = CastKind::Spell(SpellCast::new(free, resolving.is_some()));
    // A spell that asks its caster nothing is paid for at once, and nothing would say that it is
    // being cast. The card now on top of the library lends no ability until it is (see CR 401.5).
    // An ability that triggers on a sacrifice made while casting asks the same ([`super::in_progress`]).
    if from == Zone::Library && t.can(Capability::LendsLibraryTop)
        || t.can(Capability::WatchesCastSacrifices)
    {
        let begun = Casting::new(player, kind, CastStep::TargetCount);
        s.ask(Pending::Casting(Casting { from, ..begun }));
    }
    let mut c = Casting {
        from,
        ..Casting::new(player, kind, announcing(s, t, free))
    }
    .with_graveyard_permission(uses_later)
    .with_phyrexian_life(u8::from(for_life));
    if (uses_later && graveyard::asks(s, t, player)?) || asks_exiled_type {
        c.step = CastStep::GraveyardType;
    } else {
        begin_announcing(s, t, &mut c)?;
    }
    advance(s, t, sink, c)
}

/// Turns to the first thing the spell's caster announces, once it is settled what lets them cast
/// it: `c` is at the first step of announcing the spell ([`announcing`]), and a gift's opponent is
/// chosen before that.
#[inline]
pub(super) fn begin_announcing<L: Layout>(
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
        | CastStep::Outlet { .. }
        | CastStep::Modes(_)
        | CastStep::Divide { .. }
        | CastStep::Splice
        | CastStep::GraveyardType
        | CastStep::TargetType
        | CastStep::TargetChooser
        | CastStep::OpponentTarget(_)
        | CastStep::Reduced
        | CastStep::CostChoice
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

/// Moves the machine on to its next question, or finishes.
pub(super) fn advance<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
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
            | CastStep::GrantedReplicate { .. }
            | CastStep::GrantedReplicateLife
            | CastStep::Modes(_)
            | CastStep::Divide { .. }
            | CastStep::Plan
            | CastStep::PlanAfterMana { .. }
            | CastStep::Manual { .. }
            | CastStep::Objects(_)
            | CastStep::Outlet { .. }
            | CastStep::Splice
            | CastStep::GraveyardType
            | CastStep::TargetType
            | CastStep::TargetChooser
            | CastStep::OpponentTarget(_)
            | CastStep::Reduced
            | CastStep::CostChoice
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
                    let fixed = super::targets::restricted::fixed(
                        s,
                        spec,
                        entry.controller(),
                        entry.x.to_u8_saturating(),
                    );
                    c.step = CastStep::Target {
                        left: super::targets::restricted::reachable(s, spec, fixed, || {
                            target_options(s, t, &c)
                        }),
                    };
                }
                if let CastStep::Target { left: 1.. } = c.step {
                    if !spec.random {
                        break;
                    }
                    super::targets::random::announce(s, t, sink, &mut c)?;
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
        if super::targets::costs::priced(t) {
            super::targets::evidence::lock_in(s, t)?;
        }
        if c.kind == CastKind::Activation && t.can(Capability::AbilityCostReduction) {
            super::costs::lock_aimed_reduction(s, t, &mut c)?;
        }
        if super::targets::costs::priced(t) {
            c.target_life = super::targets::costs::life_added(s, t, &c)?;
        }
        // Before the costs are paid, which may sacrifice the permanent whose offer it is.
        if t.can(Capability::KeyedCostRule) {
            super::legal::granted::use_once_each_turn(s, t, sink, c.player)?;
        }
        return begin_payment(s, t, sink, c);
    }
    // Putting a triggered ability on the stack does not give its controller priority:
    // "Then the player who would have received priority does so" (see CR 117.5).
    debug_assert_eq!(s.turn().passes(), 0);
    let event = ability_event(top(s));
    s.settle_question();
    sink.push(event);
    sink.read_through(|| s.entry_words(top(s)));
    if t.listens_anywhere().hears(EventKind::Targeted) {
        top_targeted(s, t)?;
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
    if t.can(Capability::Phyrexian)
        && (super::life_for_less::asks(s, t, &mut c)? || super::color_for_life::asks(s, t, &mut c)?)
    {
        return Ok(());
    }
    if t.can(Capability::UsesPermanentToCast) {
        parts::half_up::lock_in(s, t)?;
    }
    if c.kind == CastKind::Activation {
        return if parts::mana_before_parts(s, t) {
            parts::pay_substitutes(s, t, sink, c)
        } else {
            parts::pay(s, t, sink, c, 0)
        };
    }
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
            let plans =
                mana_payment::plans(s, t, sink, &c, &mut matched, payment == Payment::Greedy)?;
            // An offered spell is payable: with no plan it would be cast for nothing, so stop.
            assert!(!plans.is_empty(), "a spell offered is payable");
            if plans.len() > 1 || crate::turn::stops::asks_payment(s, c.player) {
                ask_plan(s, c);
                return Ok(());
            }
            if let Some(plan) = plans.get(0) {
                let paying = super::owed::paying(s, t, &c);
                let exclude = spent_by_entry(s, t, entry);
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
    match c.kind {
        CastKind::Spell(_) => parts::escalate::pay_spell(s, t, sink, c),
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
    clippy::too_many_lines,
    reason = "reads the face being cast (see CR 709.3b), one thing that happens as it is after another"
)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
) -> Result<(), Full> {
    debug_assert!(!c.triggered(), "triggers finish in finish_announcing");
    s.settle_question();
    s.end_event();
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
    if t.can(Capability::ProtectsNextSpell)
        && let Some(spell) = top(s).spell().and_then(|spell| s.spell(spell))
    {
        crate::interpret::protect_next_spell(s, t, c.player, spell, c.from)?;
    }
    // A token that becomes cast is a copy of a card (see CR 707.12), not a copy of a spell,
    // which "isn't cast" (see CR 707.10) and never comes through here. Being a token does not
    // say which, so the cast copy remembers that it was cast.
    if t.can(Capability::RemembersCast)
        && let Some(spell) = top(s).object().filter(|_| top(s).spell().is_some())
        && s.object(spell.slot).is_token()
    {
        s.remember(spell.slot, Memo::Cast)?;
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
        event::settle(s, t, sink, cast)?;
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
        top_targeted(s, t)?;
    }
    if asks_crime(t) {
        top_crime(s, t, sink)?;
    }
    if t.listens_anywhere().hears(EventKind::Acted) {
        parts::waterbent(s, t, &c)?;
        crate::stack::trigger::ability_activated(s, t)?;
        parts::sacrificed(s, t, &c)?;
        parts::foraged(s, t, &c)?;
    }
    Ok(())
}

/// The [`Event::Ability`] that says `entry`, an ability on the stack. It goes straight to the
/// sink: no trigger listens to it and it changes nothing.
pub(super) fn ability_event<L: Layout>(entry: &StackEntry<L>) -> Event<L> {
    Event::Ability {
        entry: entry.clone(),
    }
}
