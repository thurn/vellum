//! Triggers on damage: from the source ("whenever this deals damage", "deals combat damage to a
//! player") and from the recipient ("whenever this creature is dealt damage", "whenever you're
//! dealt damage", "whenever a creature deals damage to you").
//!
//! Implements: none. Matches damage triggers under the rules its parent module declares.

use vellum_card::{DamageTaker, Dealing, DealtTo, Exact, Filter, Trigger};
use vellum_kernel::Number as _;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::listener::{ClassifiedTrigger, DamageTrigger, Toward};
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::batches::fire_once;
use super::subject::MatchSubject;
use super::{fire_through, visit_kind};
use crate::card::{Ability, Players, TriggerEvent, Types, Words};
use crate::combat::damage::{excess, loyalty_lost, to_each_token};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Small};
use crate::replacement::event::{self, Dealers, Event, EventKind, MatchedEvent, Recipient};
use crate::state::{ObjectRef, PendingTrigger, State, TriggerInfo};
use crate::table::GameTable;

mod apart;
mod totals;
pub(super) use apart::{match_apart, occurrences, pairs, tokens_dealing, uneven};
pub(crate) use totals::{
    SourceTotal, SourceTotals, add_source_dealt, match_dealt_total, match_dealt_totals,
};
pub(super) use totals::{Total, total_counts};

/// What a damage event says, for the source's and the recipient's triggers alike.
#[derive(Clone, Copy)]
pub(super) struct Dealt<L: Layout> {
    pub(super) source: ObjectRef<L>,
    pub(super) to: Recipient<L>,
    pub(super) amount: L::Count,
    pub(super) combat: bool,
    /// Which tokens of the source's stack dealt it.
    pub(super) dealers: Dealers<L>,
}

/// Whether damage counts for `dealing`, combat damage with `combat`.
pub(super) const fn counts(dealing: Dealing, combat: bool) -> bool {
    match dealing {
        Dealing::Any => true,
        Dealing::Combat => combat,
        Dealing::Noncombat => !combat,
    }
}

/// The source's side ([`TriggerEvent::DealsDamage`]): the damage counts when `dealing` accepts
/// it, combat or noncombat, and the recipient is one `to` accepts. "Whenever this deals damage"
/// has the source as the trigger's object and the ability's controller as its player;
/// "whenever this deals combat damage to a player" the player (or the controller of the
/// planeswalker, or the protector of the battle) as its player; and "whenever this deals combat damage to a creature" the
/// damaged creature as its object and that creature's controller as its player. Combat damage
/// is raised once for each source and recipient, so a creature that deals combat damage to two
/// blockers matches twice, once with each ([CR 603.2c]): "An ability triggers only once each
/// time its trigger event occurs. However, it can trigger repeatedly if one event contains
/// multiple occurrences."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[expect(
    clippy::too_many_arguments,
    reason = "the trigger's parts and the event's, as the other arms of the matcher read them"
)]
pub(super) fn source_side<L: Layout>(
    s: &State<L>,
    subject: &MatchSubject<'_, L>,
    whose: &Players,
    you: Seat,
    kind: DamageTrigger,
    event: TriggerEvent,
    dealt: Dealt<L>,
    words: impl Fn() -> Words,
) -> Option<TriggerInfo<L>> {
    let Dealt {
        source,
        to,
        amount,
        combat,
        dealers,
    } = dealt;
    let DamageTrigger::Source {
        dealing,
        to: toward,
    } = kind;
    if !counts(dealing, combat) || !is_enough(event, dealt) {
        return None;
    }
    let whose = |player: Seat| {
        if let vellum_card::Players::Who(
            inner,
            vellum_card::Condition::Compare(
                vellum_card::Amount::PlayerCounters(vellum_card::Players::You, kind),
                op,
                vellum_card::Amount::Fixed(n),
            ),
        ) = *whose
        {
            s.is_for(inner, player, you)
                && op.holds(
                    i32::try_from(vellum_kernel::UnsignedNumber::to_u64(
                        s.player_counters_of(player, *kind),
                    ))
                    .unwrap_or(i32::MAX),
                    i32::from(*n),
                )
        } else if let Players::OwnerOf(vellum_card::Objects::TriggeredOn) = *whose {
            // "Its owner", of the creature that deals the damage.
            s.object(source.slot).owner() == Some(player)
        } else {
            s.is_for(whose, player, you)
        }
    };
    match (toward, to) {
        (Toward::Anything, _) => subject
            .matches_source(source, words)
            .then(|| TriggerInfo::new(Some(source), you, in_all(s, dealt))),
        (Toward::Each, to) => {
            (subject.matches_source(source, words)).then(|| about_the_recipient(s, to, amount))
        }
        (
            Toward::Player | Toward::PlayerOrPlaneswalker | Toward::PlayerOrBattle,
            Recipient::Player(player),
        ) if whose(player) && subject.matches_source(source, &words) => {
            Some(TriggerInfo::new(Some(source), player, amount))
        }
        (Toward::PlayerOrPlaneswalker, Recipient::Permanent(object)) => {
            planeswalker_controller(s, object)
                .filter(|&player| whose(player) && subject.matches_source(source, &words))
                .map(|player| TriggerInfo::new(Some(source), player, amount))
        }
        // "A battle" is any, whoever controls or protects it.
        (Toward::PlayerOrBattle, Recipient::Permanent(object)) => battle_protector(s, object)
            .filter(|_| subject.matches_source(source, &words))
            .map(|player| TriggerInfo::new(Some(source), player, amount)),
        (Toward::Permanent, Recipient::Permanent(object)) => {
            let TriggerEvent::DealsDamage {
                to: recipient @ (DealtTo::Permanent(filter) | DealtTo::SoleTarget(filter)),
                exactly_toughness,
                ..
            } = event
            else {
                return None;
            };
            if matches!(recipient, DealtTo::SoleTarget(_)) && !s.is_sole_target(source, object) {
                return None;
            }
            subject
                .matches_source(source, &words)
                .then(|| damaged_permanent(subject, filter, object, &words))
                .flatten()
                .filter(|_| {
                    !exactly_toughness || {
                        let each = dealers.each(vellum_kernel::UnsignedNumber::to_u64(amount));
                        equals_toughness(s, object, each)
                    }
                })
                .map(|player| {
                    // "Whenever a spell deals damage to this creature": the creature's
                    // controller is "you", so the player kept is who controlled the source,
                    // which can't be read once a spell has resolved (see CR 608.2h).
                    let player = if event.records_dealers_controller() {
                        s.controller(source.slot)
                    } else {
                        player
                    };
                    TriggerInfo::new(Some(object), player, amount)
                })
        }
        (
            Toward::Player
            | Toward::PlayerOrPlaneswalker
            | Toward::PlayerOrBattle
            | Toward::Permanent,
            Recipient::Player(_),
        )
        | (Toward::Player, Recipient::Permanent(_)) => None,
    }
}

/// All of the damage `dealt`, for a trigger on its source that triggers once however many tokens of a
/// stack were dealt it. Where each token of a stack dealt it to itself, each of them triggers for its
/// own.
fn in_all<L: Layout>(s: &State<L>, dealt: Dealt<L>) -> L::Count {
    if dealt.to == Recipient::Permanent(dealt.source) {
        return dealt.amount;
    }
    to_each_token(s, dealt.to, dealt.amount, dealt.combat)
}

/// What a trigger on damage to "a permanent or player" carries: the permanent with its controller,
/// or the player and no object ([`vellum_card::Recipients::DAMAGED`]).
fn about_the_recipient<L: Layout>(
    s: &State<L>,
    to: Recipient<L>,
    amount: L::Count,
) -> TriggerInfo<L> {
    match to {
        Recipient::Permanent(object) => {
            TriggerInfo::new(Some(object), s.controller(object.slot), amount)
        }
        Recipient::Player(player) => TriggerInfo::new(None, player, amount),
    }
}

/// Whether the damage `dealt` to one player or permanent is as much as `event` asks, "deals 6 or more damage to an
/// opponent" ([`Trigger::deals_at_least_to_player`]) or "deals exactly 1 damage to you"
/// ([`Trigger::deals_exactly_to_player`], [`Trigger::deals_exactly_to_each`]). One source deals one amount at one
/// time (see CR 510.2), so its damage event has all of it. The damage that several tokens of a stack
/// deal is one event for all of them, and each token is a source of its own share ([`Dealers`]).
#[inline]
fn is_enough<L: Layout>(event: TriggerEvent, dealt: Dealt<L>) -> bool {
    use vellum_kernel::UnsignedNumber as _;
    let (n, exactly) = if let TriggerEvent::DealsDamage {
        at_least: Some(least),
        ..
    } = event
    {
        (least, false)
    } else if let TriggerEvent::Exactly(Exact::DamageToPlayer(n) | Exact::DamageToEach(n)) = event {
        (n, true)
    } else {
        return true;
    };
    let each = dealt.dealers.each(dealt.amount.to_u64());
    if exactly {
        each == u64::from(n)
    } else {
        each >= u64::from(n)
    }
}

/// `info` with the player that `source` attacks in place of the player it dealt combat damage to, for
/// an ability that says "defending player" ([`vellum_card::Ability::names_defender_of_damage`]):
/// damage may have been dealt to another player's planeswalker instead (see [CR 508.5]): "the
/// defending player it's referring to is the player that creature is attacking, the controller of the
/// planeswalker that creature is attacking". The creature is still in combat as the ability
/// triggers, and the player stays the one recorded once it is not. One that attacks nobody, as a
/// blocking creature, has no defending player, so nothing the ability names exists and it is not
/// put on the stack.
///
/// [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
#[cold]
#[inline(never)]
pub(super) fn with_defender<L: Layout>(
    s: &State<L>,
    source: ObjectRef<L>,
    info: TriggerInfo<L>,
) -> Option<TriggerInfo<L>> {
    let defender = s
        .defending_player(source.slot)
        .filter(|_| s.is_current(source))?;
    Some(TriggerInfo::new(info.object, defender, info.amount))
}

/// Has `pending`, an ability that triggered as `e` dealt damage to a permanent, carry the source of
/// that damage beside the permanent, if its effect says "that Archer"
/// ([`vellum_card::Objects::TriggeredDealer`]).
#[cold]
#[inline(never)]
pub(super) fn carry_dealer<L: Layout>(
    s: &mut State<L>,
    ability: &Ability,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
) -> Result<(), Full> {
    if let &MatchedEvent::Damage { source, .. } = e
        && ability.names_triggered_dealer()
    {
        pending.info = s.carry_dealer(pending.info, source)?;
    }
    Ok(())
}

/// Whether the `amount` dealt to the permanent `object` is its toughness, "damage equal to that
/// creature's toughness" ([`vellum_card::Trigger::deals_damage_equal_to_toughness`]). It is
/// matched as the damage is dealt, before a source with wither or infect puts its counters
/// (see [CR 120.4b]): "Abilities that trigger when damage is dealt trigger now and wait to be put on
/// the stack." `amount` is what one source dealt.
///
/// [CR 120.4b]: https://yawgatog.com/resources/magic-rules/#R1204b
#[cold]
#[inline(never)]
fn equals_toughness<L: Layout>(s: &State<L>, object: ObjectRef<L>, amount: u64) -> bool {
    let toughness = s.derived(object.slot).toughness.to_i64();
    u64::try_from(toughness).is_ok_and(|toughness| toughness == amount)
}

/// The controller of a permanent dealt damage that the trigger's filter accepts, read for the
/// ability's controller after the event (see [CR 603.10]), as [`planeswalker_controller`]
/// reads a planeswalker. A permanent that has left the battlefield since is no longer one.
///
/// [CR 603.10]: https://yawgatog.com/resources/magic-rules/#R60310
#[cold]
#[inline(never)]
fn damaged_permanent<L: Layout>(
    subject: &MatchSubject<'_, L>,
    filter: &Filter,
    object: ObjectRef<L>,
    words: impl Fn() -> Words,
) -> Option<Seat> {
    let s = subject.state;
    // "This creature" is the ability's own permanent, which a filter read without the ability
    // can't name.
    let accepts = || {
        if *filter == Filter::OneOf(&vellum_card::Objects::This) {
            subject.source == Some(object.slot)
        } else if *filter == Filter::OneOf(&vellum_card::Objects::AttachedTo) {
            // "Enchanted planeswalker": what the ability's permanent is attached to as the
            // damage is dealt, before state-based actions can separate them.
            (subject.source)
                .is_some_and(|source| s.object(source).attached_to() == Some(object.slot))
        } else {
            filter.matches(s, subject.table, object.slot, subject.controller, &words())
        }
    };
    (s.permanent(object).is_some() && accepts()).then(|| s.controller(object.slot))
}

/// The controller of a planeswalker dealt combat damage. Check the recipient's types
/// after the event ([CR 603.10]): "continuous effects that exist at that time are used to
/// determine what the trigger conditions are and what the objects involved in the event
/// look like."
///
/// [CR 603.10]: https://yawgatog.com/resources/magic-rules/#R60310
#[cold]
#[inline(never)]
fn planeswalker_controller<L: Layout>(s: &State<L>, object: ObjectRef<L>) -> Option<Seat> {
    (s.permanent(object).is_some() && s.derived(object.slot).types.contains(Types::PLANESWALKER))
        .then(|| s.controller(object.slot))
}

/// The protector of a battle dealt damage, or its controller where it has none, read after the
/// event as [`planeswalker_controller`] reads a planeswalker. The battle is still there: one
/// whose last defense counter the damage removed is put into a graveyard, or defeated, only
/// later (see CR 704.3). None for any other permanent.
#[cold]
#[inline(never)]
pub(crate) fn battle_protector<L: Layout>(s: &State<L>, object: ObjectRef<L>) -> Option<Seat> {
    (s.permanent(object).is_some() && s.derived(object.slot).types.contains(Types::BATTLE)).then(
        || {
            s.protector(object.slot)
                .unwrap_or_else(|| s.controller(object.slot))
        },
    )
}

/// The recipient's side ([`TriggerEvent::IsDealtDamage`] and, once the amount is found to be
/// enough, [`TriggerEvent::IsDealtDamageAtLeast`]): the permanent dealt the damage,
/// with its controller; the player dealt it; or the source that dealt it to the player. Which
/// occurrences of an event are offered to which form is [`dealt_damage`]'s and
/// [`match_combat_dealt`]'s choice, so this reads only what the occurrence says.
pub(super) fn recipient_side<L: Layout>(
    s: &State<L>,
    subject: &MatchSubject<'_, L>,
    whose: impl Fn(Seat) -> bool,
    taker: DamageTaker,
    dealing: Dealing,
    dealt: Dealt<L>,
    words: impl Fn() -> Words,
) -> Option<TriggerInfo<L>> {
    if !counts(dealing, dealt.combat) {
        return None;
    }
    match (taker, dealt.to) {
        (DamageTaker::Permanent, Recipient::Permanent(object)) => subject
            .matches(object, words)
            .then(|| TriggerInfo::new(Some(object), s.controller(object.slot), dealt.amount)),
        (DamageTaker::Player, Recipient::Player(player)) => {
            whose(player).then(|| TriggerInfo::new(None, player, dealt.amount))
        }
        (DamageTaker::PlayerOrPlaneswalker, to) => {
            let harmed = match to {
                Recipient::Player(player) => Some(player),
                Recipient::Permanent(object) => planeswalker_controller(s, object),
            };
            harmed
                .filter(|&player| whose(player))
                .map(|player| TriggerInfo::new(None, player, dealt.amount))
        }
        (DamageTaker::PlayerBySource, Recipient::Player(player)) => (whose(player)
            && subject.matches_source(dealt.source, &words))
        .then(|| TriggerInfo::new(Some(dealt.source), player, dealt.amount)),
        (DamageTaker::PermanentBySource, Recipient::Permanent(object)) => {
            (subject.matches(object, words)).then(|| by_its_controller(s, dealt))
        }
        // "Is dealt damage by an attacking creature": the source is read as the damage was dealt.
        (DamageTaker::PermanentByMatching(sources), Recipient::Permanent(object)) => (subject
            .accepts_dealer(sources, dealt.source, words())
            && subject.matches(object, words))
        .then(|| by_its_controller(s, dealt)),
        (DamageTaker::PlayerOrPermanentBySource, to) => {
            let harmed = match to {
                Recipient::Player(player) => player,
                Recipient::Permanent(object) => s.controller(object.slot),
            };
            (whose(harmed) && subject.matches_source(dealt.source, &words))
                .then(|| by_its_controller(s, dealt))
        }
        // "One or more" sources: no one of them is the ability's object.
        (DamageTaker::PlayersByController, Recipient::Player(player)) => {
            (whose(player) && subject.matches_source(dealt.source, &words)).then(|| {
                let controller = crate::combat::damage::source_controller(s, dealt.source);
                TriggerInfo::new(None, controller, L::Count::ZERO)
            })
        }
        (
            DamageTaker::Permanent
            | DamageTaker::PermanentBySource
            | DamageTaker::PermanentByMatching(_),
            Recipient::Player(_),
        )
        | (
            DamageTaker::Player | DamageTaker::PlayerBySource | DamageTaker::PlayersByController,
            Recipient::Permanent(_),
        ) => None,
    }
}

/// What a trigger on each source of damage records of the damage `dealt`: the source, "that
/// source's controller" and how much it dealt.
#[cold]
#[inline(never)]
fn by_its_controller<L: Layout>(s: &State<L>, dealt: Dealt<L>) -> TriggerInfo<L> {
    let controller = crate::combat::damage::source_controller(s, dealt.source);
    TriggerInfo::new(Some(dealt.source), controller, dealt.amount)
}

/// The form of a recipient-side trigger, or `None` for any other trigger.
#[inline]
fn taker(event: TriggerEvent) -> Option<DamageTaker> {
    match ClassifiedTrigger::classify(event) {
        Ok(ClassifiedTrigger::DealtDamage { to, .. }) => Some(to),
        Ok(ClassifiedTrigger::DealtDamageAtLeast(_)) => Some(DamageTaker::Permanent),
        _ => None,
    }
}

/// [`super::match_event`] for a damage event, as its recipient sees it: out of line, since only
/// a game with an ability that triggers on being dealt damage looks.
///
/// Noncombat damage is one event for each source and recipient, so every form matches it,
/// unless several sources deal it at once ([`AtOnce`]): it is then read as combat damage is.
/// Combat damage is matched here only by the forms that count each source
/// ([`DamageTaker::by_source`]: "a source deals damage to you" triggers once for each
/// source). The other two count each recipient once for all the combat damage of a step
/// (see [CR 510.2]): "all combat damage that's been assigned is dealt simultaneously." So they
/// see the step's totals, after it, in [`match_combat_dealt`].
///
/// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
#[cold]
#[inline(never)]
pub(super) fn dealt_damage<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &Event<L>,
) -> Result<(), Full> {
    let Some(matched) = e.as_dealt_damage() else {
        return Ok(());
    };
    let MatchedEvent::DealtDamage { combat, .. } = matched else {
        return Ok(());
    };
    let parts = uneven(s, &matched);
    let mut visited = Vec::new();
    visit_kind(
        s,
        t,
        EventKind::DealtDamage,
        &mut |s, trigger, of, words| {
            match taker(trigger.event) {
                Some(taker) if taker.by_source() => {}
                Some(_) if !combat && !s.deals_at_once() => {}
                Some(_) | None => return Ok(()),
            }
            if trigger.batched {
                return fire_once(s, t, trigger, of, &matched, words, &mut visited);
            }
            if let Some(parts) = &parts
                && counts_each_source(trigger)
            {
                return (parts.iter())
                    .try_for_each(|part| fire_through(s, t, trigger, of, part, words));
            }
            fire_through(s, t, trigger, of, &matched, words)
        },
    )?;
    for part in parts.as_ref().map_or(std::slice::from_ref(&matched), |p| p) {
        offer_delayed(s, t, part, &counts_each_source)?;
    }
    if combat || s.deals_at_once() {
        return Ok(());
    }
    offer_delayed(s, t, &matched, &|trigger| !counts_each_source(trigger))
}

/// Offers damage as its recipient sees it to the delayed triggers waiting that `takes` accepts:
/// "until end of turn, whenever a creature an opponent controls is dealt damage". One that counts
/// each source ([`counts_each_source`]) is offered each source's damage, and any other each
/// recipient once for all the damage dealt to it at one time.
fn offer_delayed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    dealt: &MatchedEvent<L>,
    takes: &dyn Fn(&Trigger) -> bool,
) -> Result<(), Full> {
    if s.delayed().is_empty() {
        Ok(())
    } else {
        super::delayed::match_delayed(s, t, dealt, takes)
    }
}

/// Whether each source of the damage dealt at one time is an occurrence of its own for `trigger`
/// ([`DamageTaker::by_source`]).
pub(super) fn counts_each_source(trigger: &Trigger) -> bool {
    taker(trigger.event).is_some_and(DamageTaker::by_source)
}

/// One recipient of a step's combat damage, with the damage dealt to it after prevention and
/// replacement and the first source that dealt it. `to` is `None` only in the default a fixed
/// queue fills with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct CombatTotal<L: Layout = Small> {
    to: Option<Recipient<L>>,
    source: ObjectRef<L>,
    amount: L::Count,
}

/// The recipients of a step's combat damage, each once, in the order first dealt. Combat
/// assigns at most 128 parts of damage, so it holds every recipient.
pub(crate) type CombatTotals<L> = <L as Layout>::Queue<CombatTotal<L>, 128>;

/// The noncombat damage that the several sources of one instruction deal at once, as three
/// creatures that each deal damage to one player do. Each recipient is dealt it once for the
/// triggers that count recipients ([CR 603.2c]): "An ability triggers only once each time its
/// trigger event occurs." So they see the totals ([`AtOnce::offer`]), as they do those of combat
/// damage, and not each source's part.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
///
/// A creature that they together deal excess damage is dealt it once, in one amount
/// ([`excess::Shared`]).
pub(crate) struct AtOnce<L: Layout> {
    totals: Option<CombatTotals<L>>,
    excess: Option<excess::Shared<L>>,
    /// The loyalty of each planeswalker before the damage, where an ability triggers on its loss.
    loyalty: Option<Vec<loyalty_lost::Had<L>>>,
}

impl<L: Layout> AtOnce<L> {
    /// Begins the damage of `sources` sources: nothing is kept of one source's, or in a game
    /// with no ability that triggers on a recipient being dealt damage.
    pub(crate) fn begin(s: &mut State<L>, t: &GameTable, sources: usize) -> Self {
        let keeps = sources > 1 && t.listens_anywhere().hears(EventKind::DealtDamage);
        let excess = (sources > 1).then(|| excess::Shared::new(t)).flatten();
        let loyalty = (sources > 1).then(|| loyalty_lost::before(s, t)).flatten();
        if keeps || excess.is_some() || loyalty.is_some() {
            s.set_dealing_at_once(true);
        }
        AtOnce {
            totals: keeps.then(Default::default),
            excess,
            loyalty,
        }
    }

    /// Reads what [`AtOnce::add`] needs of `to` before `source` deals damage to it.
    #[inline]
    pub(crate) fn before(
        &mut self,
        s: &State<L>,
        t: &GameTable,
        source: ObjectRef<L>,
        to: Recipient<L>,
    ) {
        if let Some(shared) = &mut self.excess {
            shared.before(s, t, source, to);
        }
    }

    /// Notes that `source` dealt `amount` damage to `to`, after prevention and replacement.
    pub(crate) fn add(
        &mut self,
        s: &State<L>,
        t: &GameTable,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        if let Some(shared) = &mut self.excess {
            shared.add(s, t, source, to, amount);
        }
        match &mut self.totals {
            Some(totals) => add_combat_dealt(totals, source, to, amount),
            None => Ok(()),
        }
    }

    /// Offers each recipient's total to the triggers, once all the damage is dealt.
    pub(crate) fn offer(self, s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
        if let Some(shared) = self.excess {
            s.set_dealing_at_once(false);
            shared.offer(s, t)?;
        }
        if let Some(before) = self.loyalty {
            s.set_dealing_at_once(false);
            loyalty_lost::announce(s, t, &before)?;
        }
        let Some(totals) = self.totals else {
            return Ok(());
        };
        s.set_dealing_at_once(false);
        match_totals(s, t, &totals, false)
    }
}

/// Adds the combat damage `source` dealt to `to` to the step's totals ([`CombatTotals`]).
/// Damage that was all prevented was not dealt, and triggers nothing ([CR 603.2g]): "An event
/// that's prevented or replaced won't trigger anything."
///
/// [CR 603.2g]: https://yawgatog.com/resources/magic-rules/#R6032g
#[cold]
#[inline(never)]
pub(crate) fn add_combat_dealt<L: Layout>(
    totals: &mut CombatTotals<L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
) -> Result<(), Full> {
    if amount.is_zero() {
        return Ok(());
    }
    if let Some(total) = totals
        .as_mut_slice()
        .iter_mut()
        .find(|total| total.to == Some(to))
    {
        total.amount = total.amount.checked_add(amount).ok_or_else(Full::here)?;
        return Ok(());
    }
    totals.push(CombatTotal {
        to: Some(to),
        source,
        amount,
    })
}

/// After a step's combat damage is dealt, offers each recipient's total to the triggers that
/// count each recipient once ([`DamageTaker::Permanent`], [`DamageTaker::Player`]): a creature
/// blocked by two creatures is dealt their damage at once and triggers once, for the total
/// (see CR 510.2). A creature dealt lethal damage still triggers, since state-based actions are
/// checked only after (see CR 704.3). A first-strike step and the regular step that follows
/// are two steps, and each triggers, an ability that says "one or more opponents" among them: each
/// step's damage is an event of its own.
#[cold]
#[inline(never)]
pub(crate) fn match_combat_dealt<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    totals: &CombatTotals<L>,
) -> Result<(), Full> {
    let outer = event::interrupt(s, t);
    match_totals(s, t, totals, true)?;
    event::resume(s, outer);
    Ok(())
}

/// [`match_combat_dealt`] for the totals of combat damage or of noncombat damage dealt at once
/// ([`AtOnce`]).
fn match_totals<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    totals: &CombatTotals<L>,
    combat: bool,
) -> Result<(), Full> {
    for total in totals.iter() {
        let Some(to) = total.to else { continue };
        let amount = match to {
            Recipient::Permanent(object) if L::Multiplicity::SUPPORTED && combat => {
                each_token(s, object, total.amount)?
            }
            Recipient::Permanent(_) | Recipient::Player(_) => total.amount,
        };
        let matched = MatchedEvent::DealtDamage {
            source: total.source,
            to,
            amount,
            combat,
            dealers: Dealers::ONE,
        };
        let mut visited = Vec::new();
        visit_kind(
            s,
            t,
            EventKind::DealtDamage,
            &mut |s, trigger, of, words| match taker(trigger.event) {
                Some(taker) if !taker.by_source() && trigger.batched => {
                    fire_once(s, t, trigger, of, &matched, words, &mut visited)
                }
                Some(taker) if !taker.by_source() => {
                    fire_through(s, t, trigger, of, &matched, words)
                }
                Some(_) | None => Ok(()),
            },
        )?;
        offer_delayed(s, t, &matched, &|trigger| !counts_each_source(trigger))?;
    }
    Ok(())
}

/// One token's share of `amount` combat damage that `object` dealt or was dealt, where it is a
/// stack of tokens. Each token is a permanent of its own, so "3 or more damage" counts what one
/// of them dealt or was dealt. Any other object's share is all of it.
fn each_token<L: Layout>(
    s: &State<L>,
    object: ObjectRef<L>,
    amount: L::Count,
) -> Result<L::Count, Full> {
    use vellum_kernel::UnsignedNumber as _;
    let members = if s.is_current(object) {
        s.multiplicity(object.slot)
    } else {
        1
    };
    if members > 1 {
        L::Count::try_from_u64(amount.to_u64() / members).ok_or_else(Full::here)
    } else {
        Ok(amount)
    }
}
