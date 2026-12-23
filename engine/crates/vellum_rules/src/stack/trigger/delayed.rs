//! Offers the events of the game to the delayed-trigger store, beside the step beginnings and
//! source departures its own module matches (`stack::delayed_triggers`).
//!
//! Implements: none. It matches events for the delayed triggers `stack::delayed_triggers` owns.

use vellum_card::Subject;
use vellum_kernel::Number as _;
use vellum_kernel::listener::{AttackTrigger, ClassifiedTrigger};
use vellum_kernel::stacks::{TokenMultiplicity as _, TriggerBatch as _};

use super::look_back::{Departure, keep_last_known, look_back, look_back_kinds};
use super::subject::MatchSubject;
use super::{ability, fires, times};
use crate::card::Words;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{MatchedEvent, Reason};
use crate::state::{PendingTrigger, State, TriggerInfo, Zone};
use crate::table::GameTable;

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
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn match_delayed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &MatchedEvent<L>,
) -> Result<(), Full> {
    let turn = s.turn().number();
    let mut i = 0;
    while i < s.delayed().len() {
        let d = s.delayed()[i];
        // Earthbend waits for its land to leave, which only `fire_on_leaving` matches.
        if d.of.ability.is_earthbend() || d.turn.is_some_and(|due| due.get() != turn) {
            i += 1;
            continue;
        }
        let Some(trigger) = ability(t, &d.of).trigger() else {
            i += 1;
            continue;
        };
        let Ok(classified) = ClassifiedTrigger::classify(trigger.event) else {
            i += 1;
            continue;
        };
        if classified.kind() != e.kind() {
            i += 1;
            continue;
        }
        let once = trigger.until.is_none();
        let carried = d.info != TriggerInfo::default();
        let mut of = d.of;
        let mut fired = false;
        if let (
            ClassifiedTrigger::Attack(AttackTrigger::Attacks),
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
                if !subject.matches(object, words) {
                    continue;
                }
                let info = if carried {
                    d.info
                } else {
                    TriggerInfo::new(Some(object), you, L::Count::ZERO)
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
        } else if let Some(info) = fires(s, t, trigger, &mut of, e, None)? {
            let info = if carried { d.info } else { info };
            let times = if once { 1 } else { times(s, t, trigger, e) };
            fired = queue(
                s,
                t,
                PendingTrigger {
                    of,
                    info,
                    words: None,
                    batch: Default::default(),
                },
                times,
            )?;
        }
        if fired && once {
            s.remove_delayed(i);
        } else {
            i += 1;
        }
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
            let of = s.delayed()[i].of;
            if of.ability.is_earthbend() {
                continue;
            }
            let Some(trigger) = ability(t, &of).trigger() else {
                continue;
            };
            let heard = ClassifiedTrigger::classify(trigger.event).is_ok_and(|classified| {
                look_back_kinds(to, reason).any(|kind| kind == classified.kind())
            });
            if heard && trigger.until.is_some() && matches!(trigger.subject, Subject::A(_)) {
                look_back(
                    s,
                    t,
                    trigger,
                    of,
                    &Words::NONE,
                    Departure { object, to },
                    false,
                )?;
            }
        }
        keep_last_known(s, object, waiting)?;
    }
    Ok(())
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
