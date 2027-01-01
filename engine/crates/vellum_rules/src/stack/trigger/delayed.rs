//! Offers the events of the game to the delayed-trigger store, beside the step beginnings and
//! source departures its own module matches (`stack::delayed_triggers`).
//!
//! Implements: none. It matches events for the delayed triggers `stack::delayed_triggers` owns.

use vellum_card::{ChosenKind, Filter, Players, Subject, Trigger, TriggerEvent};
use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::listener::{AttackTrigger, ClassifiedTrigger};
use vellum_kernel::memos::LinkKind;
use vellum_kernel::stacks::{TokenMultiplicity as _, TriggerBatch as _};

use super::batches::token_share;
use super::look_back::{Departure, keep_last_known, look_back, look_back_kinds};
use super::subject::MatchSubject;
use super::times::{self, times};
use super::{ability, attack, batches, fires};
use crate::card::Words;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{MatchedEvent, Reason, Recipient};
use crate::state::{
    AbilityRef, DelayedTrigger, ObjectRef, PendingTrigger, State, TriggerInfo, TriggeredAbility,
    Zone,
};
use crate::table::{Capability, GameTable};

/// Matches `e`, an event other than a step's beginning, against each waiting delayed ability, and
/// queues the ones that trigger. One without a stated duration triggers once and is removed
/// (see [CR 603.7b]): "A delayed triggered ability will trigger only once—the next time its
/// trigger event occurs—unless it has a stated duration, such as “this turn.”" One with a
/// duration ([`vellum_card::Trigger::until`]) stays until `delayed_triggers::expire` removes it.
/// Of several occurrences in one event, one without a duration triggers on one: "If its trigger
/// event occurs more than once simultaneously and the ability doesn't have a stated duration,
/// the controller of the delayed triggered ability chooses which event causes the ability to
/// trigger." The engine takes the first attacker in battlefield order rather than asking, as no
/// card yet makes the choice matter.
///
/// An ability that carries an object or an amount from the effect that made it keeps what it
/// carries; one that carries nothing takes the event's object and player, as a permanent's
/// does. An ability about each attacker of a declaration (a subject other than the source)
/// triggers once for each attacker its subject accepts, with that attacker as its object (see
/// [CR 603.2c]): "An ability triggers only once each time its trigger event occurs. However, it
/// can trigger repeatedly if one event contains multiple occurrences."
///
/// An ability on damage about a carried object, "whenever that creature deals combat damage
/// this turn", matches only damage whose source is that object, and its amount is the damage
/// dealt: "exile that many cards". A permanent that left the battlefield and returned is a new
/// object, so it is not watched (see CR 400.7). One about a
/// carried player, "whenever a creature you control deals combat damage to that player this
/// turn", matches only damage dealt to them, and is about the event's object and player. "When that
/// player next casts a spell" matches only the spells they cast in the same way. One about
/// the permanent that made it, "until your next turn, whenever a creature deals combat damage to
/// [this]", matches only damage dealt to that object, and is about each source of it.
///
/// Damage is offered as its recipient sees it once for each source and once for the total, so only
/// the abilities that `takes` accepts are matched against `e`.
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn match_delayed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &MatchedEvent<L>,
    takes: &dyn Fn(&Trigger) -> bool,
) -> Result<(), Full> {
    // An entry causes a waiting ability to trigger no more than a permanent's own.
    if let MatchedEvent::Enters { object, .. } = *e
        && s.is_current(object)
        && times::is_silent(s, t, object.slot)
    {
        return Ok(());
    }
    let turn = s.turn().number();
    let mut i = 0;
    while i < s.delayed().len() {
        let d = s.delayed()[i];
        // Earthbend waits for its land to leave, which only `fire_on_leaving` matches.
        if d.of.ability.is_earthbend() || d.turn.is_some_and(|due| due.get() != turn) {
            i += 1;
            continue;
        }
        // The first of its events of this kind (`Trigger::also`): "when you next cast an instant
        // spell ... or activate a loyalty ability" is one ability, which whichever happens first
        // triggers.
        let joined = ability(t, &d.of).trigger().and_then(|trigger| {
            trigger.events().find_map(|event| {
                ClassifiedTrigger::of(event)
                    .ok()
                    .filter(|classified| classified.kind() == e.kind())
                    .map(|classified| (event, classified))
            })
        });
        let Some((trigger, classified)) = joined.filter(|&(trigger, _)| takes(trigger)) else {
            i += 1;
            continue;
        };
        if of_another(s, &d, trigger, e) {
            i += 1;
            continue;
        }
        let Some(watched) = watching(s, trigger, &d, e) else {
            i += 1;
            continue;
        };
        let about_a_player = is_about_a_player(trigger);
        let of_the_damage = watches_damage(trigger, e);
        let trigger = &watched;
        let once = trigger.until.is_none();
        // The number a trigger "with the chosen name" carries is the name, which `named` reads,
        // the number one "of that type" carries is the type, which `of_type` reads,
        // and the player one about "that player" carries is the one it watches.
        // One about a card played this way is about the land or the spell it became.
        let carried = !trigger.chosen_name
            && !trigger.chosen_type
            && !about_a_player
            && !matches!(e, MatchedEvent::Played { .. })
            && d.info != TriggerInfo::default();
        let mut of = d.of;
        let mut fired = false;
        if let (
            ClassifiedTrigger::Attack(
                kind @ (AttackTrigger::Attacks | AttackTrigger::AttacksBattle),
            ),
            &MatchedEvent::Attack { attackers, .. },
        ) = (classified, e)
            && !matches!(trigger.subject, Subject::This | Subject::AttachedTo)
        {
            let you = of.controller.seat();
            // In battlefield order, so each attacker's trigger waits in the same place every run.
            for index in 0..s.battlefield().len() {
                let attacker = s.battlefield()[index];
                if !attackers.contains(attacker) {
                    continue;
                }
                let object = s.object_ref(attacker);
                let subject = MatchSubject {
                    state: s,
                    table: t,
                    subject: &trigger.subject,
                    source: of.source.map(|r| r.slot),
                    controller: you,
                };
                let words = || {
                    of.source
                        .map_or(crate::card::Words::NONE, |r| s.words_of(r.slot))
                };
                // "Whenever that creature attacks the monarch this turn" watches one creature.
                let watched = if matches!(trigger.subject, Subject::Carried(_)) {
                    carries(s, d.info, object)
                } else {
                    subject.matches(object, words)
                };
                if !watched || !attack::attacks_what_it_names(s, t, (trigger, kind), &of, attacker)
                {
                    continue;
                }
                // A number carried alone, as "for each creature card put into your graveyard
                // this way" is, leaves the ability about the creature that attacks.
                let number_alone = !once && d.info.object.is_none() && !d.info.carries_group();
                let info = if carried && !number_alone {
                    d.info
                } else {
                    let number = if carried {
                        d.info.amount
                    } else {
                        L::Count::ZERO
                    };
                    TriggerInfo::new(Some(object), you, number)
                };
                let batch = if !once && L::Multiplicity::SUPPORTED && s.multiplicity(attacker) > 1 {
                    L::Batch::of(s.multiplicity(attacker), false).unwrap_or_default()
                } else {
                    Default::default()
                };
                fired |= queue(
                    s,
                    t,
                    PendingTrigger {
                        of,
                        info,
                        words: None,
                        batch,
                    },
                    1,
                )?;
                if fired && once {
                    break;
                }
            }
        } else if let TriggerEvent::PlayerAttacks(declared) = trigger.event
            && declared.per_defender()
            && let &MatchedEvent::Attack { player, attackers } = e
        {
            let groups =
                attack::delayed_groups(s, t, (trigger, declared), of, (player, attackers))?;
            for pending in groups.into_iter().take(if once { 1 } else { usize::MAX }) {
                let times = if once { 1 } else { times(s, t, trigger, e) };
                fired |= queue(s, t, pending, times)?;
            }
        } else if let Some(info) = fires(s, t, trigger, &mut of, e, None)?
            && (!trigger.chosen_name || named(s, t, d.info.amount, info.object))
            && (!trigger.chosen_type || of_type(s, t, trigger.event, d.info.amount, info.object))
        {
            let mut info = if !carried {
                info
            } else if of_the_damage {
                if d.info.carries_group() {
                    info
                } else {
                    // Keep the player from the damage event so effects naming "each other opponent"
                    // exclude the player who was dealt the damage rather than the player carried by
                    // the delaying event.
                    TriggerInfo {
                        subject: info.subject,
                        amount: info.amount,
                        ..d.info
                    }
                }
            } else if trigger.event.is_cast() && d.info.object.is_none() && !d.info.carries_group()
            {
                // "When you next cast an instant or sorcery spell this turn, copy that spell X
                // times" is about the spell, and the number was settled as the ability was made
                // (see CR 608.2h).
                TriggerInfo {
                    amount: d.info.amount,
                    ..info
                }
            } else {
                d.info
            };
            let members = if once || !L::Multiplicity::SUPPORTED {
                1
            } else {
                members_in_event(s, trigger, of.source, e)
            };
            // Each token has its own share of the damage, and a token stack's lifelink gains life in
            // an event for each token (see CR 702.15e).
            let shares = if matches!(e, MatchedEvent::LifeGained { .. }) {
                !carried
            } else {
                members > 1 && (!carried || of_the_damage)
            };
            if L::Multiplicity::SUPPORTED
                && shares
                && let Some(share) = token_share(trigger, e, info.amount)
            {
                info.amount = share;
            }
            let batch = L::Batch::of(members, false).unwrap_or_default();
            let times = if once { 1 } else { times(s, t, trigger, e) };
            let mut pending = PendingTrigger {
                of,
                info,
                words: None,
                batch,
            };
            if trigger.batched {
                batches::carry_discarded(s, t, trigger, &mut pending, e, None)?;
            }
            // Snapshot the departing player's matching permanents before they leave the game
            // (see CR 800.4a) so last-known information is recorded when they depart (see CR 608.2h).
            if let &MatchedEvent::PlayerLost { player } = e
                && !matches!(trigger.subject, Subject::A(Filter::Any))
            {
                let you = of.controller.seat();
                let current_source = of.source.filter(|&r| s.is_current(r)).map(|r| r.slot);
                let words =
                    || current_source.map_or(crate::card::Words::NONE, |slot| s.words_of(slot));
                let subject = MatchSubject {
                    state: s,
                    table: t,
                    subject: &trigger.subject,
                    source: current_source,
                    controller: you,
                };
                let controlled: crate::bitboard::Bitboard<L::Slot> =
                    (s.battlefield().iter().copied())
                        .filter(|&slot| {
                            s.controller(slot) == player
                                && subject.matches(s.object_ref(slot), words)
                        })
                        .collect();
                if !controlled.is_empty() {
                    pending.info = s.carry_entrants(pending.info, controlled)?;
                }
            }
            fired = queue(s, t, pending, times)?;
        }
        if fired && (once || matches!(e, MatchedEvent::PlayerLost { .. })) {
            s.remove_delayed(i);
        } else {
            i += 1;
        }
    }
    Ok(())
}

/// Whether `e` is a control change of another permanent than the one `d` carries, or a card
/// played that is none of those it carries: "When you lose control of that Equipment this turn"
/// is about that Equipment alone, and "whenever you play a land or cast a spell this way" about
/// the cards the effect let its controller play. Each of those is a new object once it is played
/// (see [CR 400.7i], and see [CR 400.7h]): "If an effect allows a nonland card to be cast, other parts
/// of that effect can find the new object that card becomes after it moves to the stack as a
/// result of being cast this way." An ability about cards played "this way" no longer carries one that
/// was played under another permission than its effect gave ([`super::played_under`]).
///
/// [CR 400.7h]: https://yawgatog.com/resources/magic-rules/#R4007h
/// [CR 400.7i]: https://yawgatog.com/resources/magic-rules/#R4007i
fn of_another<L: Layout>(
    s: &State<L>,
    d: &DelayedTrigger<L>,
    trigger: &Trigger,
    e: &MatchedEvent<L>,
) -> bool {
    if !matches!(trigger.subject, Subject::Carried(_)) {
        return false;
    }
    if let MatchedEvent::ControlChanged { object, .. } = *e {
        return d.info.object != Some(object);
    }
    if let MatchedEvent::Played { object, .. } = *e {
        return !s.carries_as_moved(d.info, object);
    }
    false
}

/// Whether a granted ability ([`vellum_card::Effect::GrantTrigger`]) is about the player it
/// carries: its trigger names "that player", whom the definition check lets no other granted
/// ability do. It waits for damage dealt to them or for each spell they cast for a stated duration,
/// or for the next spell they cast.
const fn is_about_a_player(trigger: &Trigger) -> bool {
    matches!(trigger.whose, Players::ThatPlayer)
        && (trigger.until.is_some() || matches!(trigger.event, TriggerEvent::Casts))
}

/// Whether `e` is damage that `trigger` watches a carried object deal. Such an ability carries no
/// amount of its own ([`vellum_card::Effect::Delay`]), so "that much" is the damage.
const fn watches_damage<L: Layout>(trigger: &Trigger, e: &MatchedEvent<L>) -> bool {
    matches!(trigger.subject, Subject::Carried(_))
        && matches!(
            e,
            MatchedEvent::Damage { .. }
                | MatchedEvent::DealtTotal { .. }
                | MatchedEvent::DealtDamage { .. }
        )
}

/// Whether `object` is the one that `carried` holds, or one of the several it does. A permanent that
/// left the battlefield and returned is a new object, so it is none of them (see CR 400.7).
fn carries<L: Layout>(s: &State<L>, carried: TriggerInfo<L>, object: ObjectRef<L>) -> bool {
    carried.object == Some(object)
        || carried.carries_group()
            && s.is_current(object)
            && s.carried_group(carried).contains(object.slot)
}

/// `trigger` as it is matched against `e`, or `None` if `e` is damage from another source than
/// the object the ability carries, as "whenever that creature deals combat damage this turn"
/// watches one creature. No subject filter reads a carried object, so once the source is that
/// object the trigger accepts any subject. It is `None` too if `e` is damage dealt to anything
/// but the player an ability is about ([`is_about_a_player`]), or a spell cast by another player;
/// once it is dealt to or cast by that player, the trigger accepts any player. An ability about damage dealt to the permanent that made it is
/// matched the same way with that permanent, since a permanent that left and returned is a new
/// object (see CR 400.7).
///
/// An ability may carry several objects, and each is watched. For "whenever either of those creatures
/// deals combat damage", all that one of them deals at one time is one event ([`MatchedEvent::DealtTotal`]). Each that deals damage triggers it.
fn watching<L: Layout>(
    s: &State<L>,
    trigger: &Trigger,
    waiting: &DelayedTrigger<L>,
    e: &MatchedEvent<L>,
) -> Option<Trigger> {
    let carried = waiting.info;
    if is_about_a_player(trigger) {
        let (&MatchedEvent::Damage {
            to: Recipient::Player(player),
            ..
        }
        | &MatchedEvent::Cast {
            controller: player, ..
        }
        | &MatchedEvent::PlayerLost { player }) = e
        else {
            return None;
        };
        if let Some(vellum_card::Duration::WhilePlayerHas(kind)) = trigger.until
            && s.player_counters_of(player, kind).is_zero()
        {
            return None;
        }
        return (player == carried.player()).then_some(Trigger {
            whose: Players::EachPlayer,
            ..*trigger
        });
    }
    if matches!(trigger.subject, Subject::This)
        && let MatchedEvent::DealtDamage { to, .. } = *e
    {
        let its_source = waiting.of.source.map(Recipient::Permanent);
        return (its_source == Some(to)).then_some(Trigger {
            subject: Subject::A(Filter::Any),
            ..*trigger
        });
    }
    // "Whenever this creature blocks or becomes blocked by a creature this combat": the matcher finds
    // the source by slot, where a creature that left and returned is a new object (see CR 400.7).
    if matches!(trigger.subject, Subject::This)
        && matches!(
            e,
            MatchedEvent::Blocked { .. } | MatchedEvent::Unblocked { .. }
        )
        && !(waiting.of.source).is_some_and(|source| s.is_current(source))
    {
        return None;
    }
    // The source is one object: the permanent that left and returned is another (see CR 400.7).
    if trigger.waits_on_its_source()
        && let MatchedEvent::Untapped { object } | MatchedEvent::ControlChanged { object, .. } = *e
    {
        return (waiting.of.source == Some(object)).then_some(Trigger {
            subject: Subject::A(Filter::Any),
            ..*trigger
        });
    }
    if !matches!(trigger.subject, Subject::Carried(_)) {
        return Some(*trigger);
    }
    let is_among = |object| carries(s, carried, object);
    let watched = if let MatchedEvent::Damage { source, .. } = *e {
        is_among(source)
    } else if let MatchedEvent::DealtTotal { source, .. } = *e {
        is_among(source)
    } else if let MatchedEvent::DealtDamage { to, .. } = *e {
        // See CR 603.7c. A new object in the same slot isn't the one the ability watches.
        matches!(to, Recipient::Permanent(object) if is_among(object))
    } else if let MatchedEvent::Visited { object, .. } = *e {
        // "For as long as that Attraction is on the battlefield, whenever you visit it".
        is_among(object)
    } else if let MatchedEvent::Unblocked { attacker } = *e {
        // "This turn, when target creature attacks and isn't blocked", in each combat of the turn.
        is_among(attacker)
    } else if let MatchedEvent::Blocked { attacker, .. } = *e
        && matches!(trigger.event, TriggerEvent::BecomesBlocked { by: None })
    {
        // "When that creature becomes blocked this turn", by a creature or by an effect
        // (see CR 509.3c).
        is_among(attacker)
    } else if let MatchedEvent::Played { .. } = *e {
        // [`of_another`] has compared the card with those the ability carries.
        true
    } else {
        return Some(*trigger);
    };
    // "When you cast it" is no land played, which the filter of a card played this way says.
    let subject = match (trigger.subject, e) {
        (Subject::Carried(filter), MatchedEvent::Played { .. }) => Subject::A(filter),
        _ => Subject::A(Filter::Any),
    };
    watched.then_some(Trigger {
        subject,
        ..*trigger
    })
}

/// Has `of`, a delayed ability that a resolving one is about to make, name one token where its source
/// is a stack of them, if it says "another". That token is split off, so that it is told from the
/// others when any of them dies: "whenever another creature dies" leaves out it alone.
pub(crate) fn name_one_token<L: Layout>(
    game: &mut Game<'_, L>,
    of: &mut AbilityRef<L, TriggeredAbility>,
) -> Result<(), Full> {
    if L::Multiplicity::SUPPORTED
        && (ability(game.table, of).trigger())
            .is_some_and(|trigger| matches!(trigger.subject, Subject::Another(_)))
        && let Some(stack) = of.source
        && game.state.is_current(stack)
        && game.state.multiplicity(stack.slot) > 1
    {
        let one = (game.state).split_token_stack(game.sink, stack.slot, 1)?;
        of.source = Some(game.state.object_ref(one));
    }
    Ok(())
}

/// Matches the permanents of one event that are about to leave the battlefield against each
/// waiting ability with a stated duration that says "whenever a creature dies this turn". It
/// looks back in time as a permanent's does (see [CR 603.10a]): "Some zone-change triggers look
/// back in time. These are leaves-the-battlefield abilities". Having a duration, it triggers for
/// each permanent of the event and goes on waiting (see [CR 603.7b]): "A delayed triggered
/// ability will trigger only once—the next time its trigger event occurs—unless it has a stated
/// duration, such as “this turn.”"
///
/// "Whenever another creature dies this turn" leaves out only the permanent that made the ability,
/// as the object it was then (see [CR 400.7]): "An object that moves from one zone to another
/// becomes a new object with no memory of, or relation to, its previous existence." If that
/// permanent leaves and returns, it is another creature.
///
/// "Whenever a creature dealt damage by that creature dies this turn"
/// ([`Filter::DEALT_DAMAGE_BY_CARRIED`]) asks what the object the ability carries dealt damage to
/// ([`dealt_damage_by`]). Both creatures may die at once, and the one that dealt the damage may
/// have left long before.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
#[cold]
#[inline(never)]
pub(super) fn match_leaving<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone, Reason)>,
) -> Result<(), Full> {
    for (left, to, reason) in leaving {
        let object = s.object_ref(left);
        let waiting = s.triggers().len();
        for i in 0..s.delayed().len() {
            let DelayedTrigger { of, info, .. } = s.delayed()[i];
            if of.ability.is_earthbend() {
                continue;
            }
            let Some(trigger) = ability(t, &of).trigger() else {
                continue;
            };
            let heard = ClassifiedTrigger::classify(trigger.event).is_ok_and(|classified| {
                look_back_kinds(to, reason).any(|kind| kind == classified.kind())
            });
            if heard
                && trigger.until.is_some()
                && let Subject::A(filter) | Subject::Another(filter) = trigger.subject
            {
                // The matcher finds "another" by slot, where the card may be a new object.
                let subject = if of.source == Some(object) {
                    trigger.subject
                } else {
                    Subject::A(filter)
                };
                let watched =
                    if t.can(Capability::DamagedByCarried) && filter.reads_damaged_by_carried() {
                        let you = of.controller.seat();
                        if !dealt_damage_by(s, t, info.object, left, &filter, you) {
                            continue;
                        }
                        let subject = if let Subject::Another(_) = subject {
                            Subject::Another(Filter::Any)
                        } else {
                            Subject::A(Filter::Any)
                        };
                        Trigger {
                            subject,
                            ..*trigger
                        }
                    } else {
                        Trigger {
                            subject,
                            ..*trigger
                        }
                    };
                look_back(
                    s,
                    t,
                    &watched,
                    of,
                    &Words::NONE,
                    Departure { object, to, reason },
                    false,
                )?;
            }
        }
        keep_last_known(s, t, object, waiting)?;
    }
    Ok(())
}

/// Whether the permanent in `left` passes `filter`, where "dealt damage by that creature"
/// ([`Filter::DEALT_DAMAGE_BY_CARRIED`]) asks whether `dealer` dealt it damage this turn. The
/// permanent remembers which object that was, so a creature that left and returned since is
/// another one (see CR 400.7), and one that has left still counts. So does "dealt damage by the
/// targeted creature" ([`Filter::DEALT_DAMAGE_BY_TARGET`]) of a lasting replacement.
#[cold]
#[inline(never)]
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other filter asks nothing about the dealer"
)]
pub(crate) fn dealt_damage_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    dealer: Option<ObjectRef<L>>,
    left: L::Slot,
    filter: &Filter,
    you: Seat,
) -> bool {
    let part = |filter: &Filter| dealt_damage_by(s, t, dealer, left, filter, you);
    match filter {
        filter if filter.is_dealt_damage_by_kept() => {
            dealer.is_some_and(|dealer| s.linked(LinkKind::Damaged, dealer).contains(left))
        }
        Filter::Not(filter) => !part(filter),
        Filter::All(filters) => filters.iter().all(part),
        Filter::AnyOf(filters) => filters.iter().any(part),
        filter => filter.matches(s, t, left, you, &Words::NONE),
    }
}

/// Whether `object`, the source of the damage a trigger "with the chosen name" waits for
/// ([`vellum_card::Trigger::with_the_chosen_name`]), has the card name numbered `name` as the
/// damage is dealt (see [CR 201.2a]): "Two or more objects have the same name if they have at
/// least one name in common". The name of no card in the game is no object's.
///
/// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
#[cold]
#[inline(never)]
fn named<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    name: L::Count,
    object: Option<ObjectRef<L>>,
) -> bool {
    let name = u16::try_from(name.to_i64())
        .ok()
        .and_then(|n| ChosenValue::<L>::of_number(ChosenKind::CardName, n))
        .and_then(|value| value.card_name(t));
    name.zip(object)
        .is_some_and(|(name, object)| s.has_name(t, object.slot, name))
}

/// Whether `object`, which a trigger "of that type" ([`vellum_card::Trigger::of_the_chosen_type`])
/// saw, has the type numbered `number`: the creature type of a spell, as it is on the stack once
/// it is cast, the color of a creature that blocked, or the planeswalker type of the permanent
/// whose ability was activated. A changeling
/// has every creature type, one that no card of the game names included.
#[cold]
#[inline(never)]
fn of_type<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    event: TriggerEvent,
    number: L::Count,
    object: Option<ObjectRef<L>>,
) -> bool {
    let kind = if matches!(event, TriggerEvent::Casts) {
        ChosenKind::CreatureType
    } else if matches!(event, TriggerEvent::BecomesBlocked { .. }) {
        ChosenKind::Color
    } else {
        ChosenKind::PlaneswalkerType
    };
    let value =
        (u16::try_from(number.to_i64()).ok()).and_then(|n| ChosenValue::<L>::of_number(kind, n));
    value.zip(object).is_some_and(|(value, object)| {
        let you = s.controller(object.slot);
        let filter = Filter::Chosen(kind);
        // A planeswalker that its ability's cost removed is read as it last was (see CR 608.2h).
        if !s.is_current(object)
            && let Some(row) = s.last_known(object)
        {
            let source = (object.slot, row);
            return crate::departed::departed_matches_x(
                s,
                t,
                filter,
                source,
                you,
                &Words::NONE,
                value.x(),
            );
        }
        filter.matches_x(s, t, object.slot, you, &Words::NONE, value.x())
    })
}

/// How many of a stack of identical tokens the event `e` is about, for the delayed ability with
/// `trigger`: the more of those the damage counts and those the event counts (see CR 603.2c).
fn members_in_event<L: Layout>(
    s: &State<L>,
    trigger: &Trigger,
    source: Option<ObjectRef<L>>,
    e: &MatchedEvent<L>,
) -> u64 {
    // Each copy that a stack entry stands for targets what the entry does.
    if let MatchedEvent::Targeted { place, .. } | MatchedEvent::PlayerTargeted { place, .. } = *e {
        return times::copies_at(s, place.into());
    }
    let damaged = super::damage::occurrences(s, trigger, e);
    damaged.max(tokens_in_event(s, trigger, source, e))
}

/// How often the event `e`, which a stack of identical tokens had together, has the delayed
/// ability with `trigger` trigger: once for each token of the stack, as [`super::times::batch`]
/// counts them for an ability of a permanent (see CR 603.2c), unless the trigger says "one or more".
/// "Another" leaves out the one token that is the source of the ability.
fn tokens_in_event<L: Layout>(
    s: &State<L>,
    trigger: &Trigger,
    source: Option<ObjectRef<L>>,
    e: &MatchedEvent<L>,
) -> u64 {
    if trigger.batched || !matches!(trigger.subject, Subject::A(_) | Subject::Another(_)) {
        return 1;
    }
    let of = |object| (object, times::members(s, object));
    let (object, tokens) = match *e {
        MatchedEvent::Enters {
            object,
            multiplicity,
            ..
        } => (object, multiplicity.get()),
        MatchedEvent::Attack { attackers, .. } if attack::each_attacker(trigger) => {
            let Some(attacker) = attackers.one_per_stack().sole() else {
                return 1;
            };
            of(s.object_ref(attacker))
        }
        MatchedEvent::Block {
            blocker: object, ..
        }
        | MatchedEvent::Unblocked { attacker: object }
        | MatchedEvent::CountersRemoved { object, .. }
        | MatchedEvent::ControlChanged { object, .. }
        | MatchedEvent::PhasesIn { object }
        | MatchedEvent::BecomesRenowned { object }
        | MatchedEvent::Fights { object }
        | MatchedEvent::Transformed { object }
        | MatchedEvent::CountersPut { object, .. }
        | MatchedEvent::Tapped { object, .. }
        | MatchedEvent::Untapped { object } => of(object),
        // These happen to a player, to a card or to a group at once, or are counted by the caller
        // ([`members_in_event`]).
        MatchedEvent::Attack { .. }
        | MatchedEvent::Damage { .. }
        | MatchedEvent::Step { .. }
        | MatchedEvent::Tokens { .. }
        | MatchedEvent::Cast { .. }
        | MatchedEvent::Discard { .. }
        | MatchedEvent::DiscardedByOpponent { .. }
        | MatchedEvent::DiscardBatch { .. }
        | MatchedEvent::PutIntoGraveyard { .. }
        | MatchedEvent::LeavesGraveyard { .. }
        | MatchedEvent::Draw { .. }
        | MatchedEvent::Targeted { .. }
        | MatchedEvent::PlayerTargeted { .. }
        | MatchedEvent::PutOntoStack { .. }
        | MatchedEvent::TargetsChosen { .. }
        | MatchedEvent::Mutated { .. }
        | MatchedEvent::TurnedFaceUp { .. }
        | MatchedEvent::DoorUnlocked { .. }
        | MatchedEvent::ClassLevel { .. }
        | MatchedEvent::BecomesMonstrous { .. }
        | MatchedEvent::DesignationTaken { .. }
        | MatchedEvent::CombatDamageBatch { .. }
        | MatchedEvent::CombatDamageToPlayersTogether { .. }
        | MatchedEvent::Blocked { .. }
        | MatchedEvent::DealtDamage { .. }
        | MatchedEvent::LifeGained { .. }
        | MatchedEvent::LifeLost { .. }
        | MatchedEvent::LifeLostExactly { .. }
        | MatchedEvent::LifeLostToEffect { .. }
        | MatchedEvent::PlayerLost { .. }
        | MatchedEvent::DealtTotal { .. }
        | MatchedEvent::CountersGotten { .. }
        | MatchedEvent::CountersPutOnPlayer { .. }
        | MatchedEvent::Cycled { .. }
        | MatchedEvent::Crime { .. }
        | MatchedEvent::RingTempted { .. }
        | MatchedEvent::CoinFlip { .. }
        | MatchedEvent::DieRolled { .. }
        | MatchedEvent::DiceKept { .. }
        | MatchedEvent::Copied { .. }
        | MatchedEvent::Acted { .. }
        | MatchedEvent::TappedForMana { .. }
        | MatchedEvent::ManaAbilityResolved { .. }
        | MatchedEvent::Attachment { .. }
        | MatchedEvent::Played { .. }
        | MatchedEvent::TappedTogether { .. }
        | MatchedEvent::ExcessDamage { .. }
        | MatchedEvent::DamagePrevented { .. }
        | MatchedEvent::UntappedInStep { .. }
        | MatchedEvent::BecomesPlotted { .. }
        | MatchedEvent::FinalSagaChapter { .. }
        | MatchedEvent::PhasesOut { .. }
        | MatchedEvent::MillsBatch { .. }
        | MatchedEvent::VotingFinished { .. }
        | MatchedEvent::OpenedAttraction { .. }
        | MatchedEvent::Visited { .. }
        | MatchedEvent::VisitRoll { .. }
        | MatchedEvent::ClaimedPrize { .. } => return 1,
    };
    let itself = matches!(trigger.subject, Subject::Another(_)) && source == Some(object);
    tokens.saturating_sub(itself.into()).max(1)
}

/// Queues `pending` `times` times if its intervening "if" clause holds (see CR 603.4), and says
/// whether it did.
fn queue<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: PendingTrigger<L>,
    times: u8,
) -> Result<bool, Full> {
    let a = ability(t, &pending.of);
    if times == 0 || !crate::interpret::condition_holds_through(s, t, &pending, a, None) {
        return Ok(false);
    }
    for _ in 0..times {
        super::queue(s, t, pending)?;
    }
    Ok(true)
}
