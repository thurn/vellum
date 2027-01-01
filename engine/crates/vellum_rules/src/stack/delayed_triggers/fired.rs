//! Delayed triggers that something other than a step fires: damage that a shield prevented, and a
//! permanent leaving the battlefield.
//!
//! Implements: none. Part of `super` (see CR 603.7b, CR 603.12, CR 701.66a).

use std::num::NonZeroU16;

use vellum_kernel::Number as _;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::{returned, source};
use crate::bitboard::Bitboard;
use crate::card::{AbilityIx, TriggerEvent};
use crate::filter::is_for_team;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::stack::trigger;
use crate::state::{DelayedTrigger, ObjectRef, State, TriggerInfo, Zone};
use crate::table::GameTable;

/// Has the reflexive ability `ability` of a prevention shield just made
/// ([`DamageInstruction::PreventDamage`](vellum_card::DamageInstruction::PreventDamage)'s `then`) wait for the shield
/// to prevent damage. It waits as a delayed ability of this turn, so it keeps the source and
/// controller a reflexive ability has (see CR 603.7d and CR 603.12), and ends with the shield at
/// end of turn ([`super::end_turn`]). No event matches it but [`fire_on_prevention`].
#[cold]
#[inline(never)]
pub(crate) fn wait_for_prevention<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
) -> Result<(), Full> {
    let (game, resolution) = run.resolving();
    let of = super::source(resolution, ability);
    let turn = NonZeroU16::new(game.state.turn().number());
    game.state
        .delay_trigger(game.sink, of, L::Count::default(), Bitboard::EMPTY, turn)
}

/// "When damage is prevented this way": fires the ability that waits for a shield that the card
/// `card` gave `player`, once the shield has prevented `amount` damage from `source`
/// (see [CR 615.5]): "The prevention takes place at the time the original event would have happened;
/// the rest of the effect takes place immediately afterward." The ability carries the amount,
/// and its "that source's controller" is the source's controller now. One shield fires one
/// ability: of two copies of a spell by one player the abilities are alike, and either may
/// answer for either shield.
///
/// [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
#[cold]
#[inline(never)]
pub(crate) fn fire_on_prevention<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (card, player): (L::Card, Seat),
    source: ObjectRef<L>,
    amount: L::Count,
) -> Result<(), Full> {
    // A shield prevents damage only from a source that is still the object it was chosen as.
    let controller = s.controller_or_owner(source.slot).unwrap_or(player);
    let mut fired = false;
    s.fire_delayed_with(
        |d| {
            let waits = !fired
                && d.of.card == card
                && d.of.controller.seat() == player
                && (trigger::ability(t, &d.of).trigger())
                    .is_some_and(|trigger| trigger.event == TriggerEvent::Reflexive);
            fired |= waits;
            waits.then(|| TriggerInfo::new(Some(source), controller, amount))
        },
        |_| false,
    )
}

/// Each earthbend waits for the same land independently (see CR 701.66a, quoted below).
fn fire_earthbend<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
    to: Zone,
    silent: bool,
) -> Result<(), Full> {
    let left = object.slot;
    let earthbent =
        |d: &DelayedTrigger<L>| d.of.ability.is_earthbend() && d.info.object == Some(object);
    if !s.delayed().iter().any(earthbent) {
        return Ok(());
    }
    if !silent && matches!(to, Zone::Graveyard | Zone::Exile) {
        // A token ceases to exist before the trigger goes on the stack (see CR 704.5d:
        // "If a token is in a zone other than the battlefield, it ceases to exist.").
        // Keep the public name for the stack in the trigger's unused amount. A face-down
        // permanent has no copiable name (see CR 708.2a), so its hidden card stays private.
        let kept = t
            .permanent_name_to_keep(s.copiable(left).name(t))
            .unwrap_or(0);
        let amount = L::Count::try_from_u64(u64::from(kept)).ok_or(Full::here())?;
        let card = s.moved_ref(left);
        s.fire_delayed_with(
            |d| {
                earthbent(d).then_some(TriggerInfo {
                    object: Some(card),
                    amount,
                    ..d.info
                })
            },
            |_| false,
        )?;
    } else {
        s.retain_delayed(|d| !earthbent(d));
    }
    Ok(())
}

/// Fires the delayed triggers that wait for their own source to leave the battlefield, of the
/// permanents of one event about to leave it: each once ([CR 603.7b]): "A delayed triggered
/// ability will trigger only once—the next time its trigger event occurs". It keeps the object
/// it carries.
///
/// It also fires or ends earthbend's (see [CR 701.66a]): "When that land dies or is put into
/// exile, return it to the battlefield tapped under your control." Each of a land's fires as it
/// goes to a graveyard or exile, and carries the card the land becomes there, which the
/// ability can find (see [CR 400.7e]): "Abilities that trigger when an object moves from one
/// zone to another ... can find the new object that it became in the zone it moved to when the
/// ability triggered, if that zone is a public zone." If that card moves on before the ability
/// resolves, or is a token that ceases to exist, the ability finds nothing (see CR 603.7c).
/// A land going anywhere else never triggers it, so the ability ends with it.
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
/// [CR 701.66a]: https://yawgatog.com/resources/magic-rules/#R70166a
/// [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e
#[cold]
#[inline(never)]
pub(crate) fn fire_on_leaving<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)> + Clone,
) -> Result<(), Full> {
    // Every ability that waits for its source may see it change control.
    let watched = t.listens_anywhere().hears(EventKind::ControlChanged);
    if watched {
        source::end_idle(s, t, leaving.clone().map(|(slot, _)| slot).collect());
    }
    for (left, to) in leaving {
        let object = s.object_ref(left);
        let silent = trigger::death_is_silent(s, t, left, to);
        fire_earthbend(s, t, object, to, silent)?;
        let idle: Vec<_> = (s.delayed().iter())
            .filter(|d| returned::waits_for_nothing(s, t, d, object))
            .copied()
            .collect();
        if !idle.is_empty() {
            s.retain_delayed(|d| !idle.contains(d));
        }
        let controller = s.controller(left);
        let owner = s.object(left).owner().unwrap_or(controller);
        // An ability about several objects, as "that token" with the card that waits for it,
        // or two such tokens: the first of them to leave triggers it, and only once (see
        // CR 603.7b: "A delayed triggered ability will trigger only once—the next time its
        // trigger event occurs—unless it has a stated duration, such as “this turn.”").
        let grouped: Vec<_> = (s.delayed().iter())
            .filter(|d| d.info.carries_group() && s.carried_group(d.info).contains(left))
            .copied()
            .collect();
        let losing: Vec<_> = (s.delayed().iter())
            .filter(|d| watched && source::loses_it(s, t, d, object))
            .copied()
            .collect();
        let (owner_team, controller_team) = (s.team(owner), s.team(controller));
        let due = |d: &DelayedTrigger<L>| {
            if d.of.ability.is_earthbend() {
                return false;
            }
            let Some(trigger) = trigger::ability(t, &d.of).trigger() else {
                return false;
            };
            // See CR 700.4: "The term dies means 'is put into a graveyard from the
            // battlefield.'" Match the object as it leaves. Even with time left in the
            // turn it cannot leave twice (see CR 400.7: "An object that moves from one
            // zone to another becomes a new object"). "When it dies under your control" asks who
            // controls it just before it leaves (see CR 603.10a), and not what it is then: the
            // subject's filter only names it. "Is put into your graveyard" asks for its owner
            // instead (see CR 404.1).
            if matches!(trigger.subject, vellum_card::Subject::Carried(_)) {
                let buried = trigger.event.to_graveyard_from_battlefield();
                let whose = if buried { owner } else { controller };
                (d.info.object == Some(object) || grouped.contains(d))
                    && (trigger.event == TriggerEvent::Leaves
                        || (matches!(to, Zone::Graveyard | Zone::Exile)
                            && trigger.event == TriggerEvent::DiesOrExiled)
                        || (to == Zone::Graveyard
                            && (buried || trigger.event == TriggerEvent::Dies)))
                    // Last: of an ability that watches the object attack, it names who is attacked.
                    && {
                        let team = if buried { owner_team } else { controller_team };
                        is_for_team(&trigger.whose, whose, d.of.controller.seat(), team)
                    }
            } else {
                d.of.source == Some(object)
                    && (losing.contains(d)
                        || (trigger.events()).any(|event| event.is_this(TriggerEvent::Leaves)))
            }
        };
        // A silenced ability cannot see this object leave again (see CR 400.7).
        if silent {
            s.retain_delayed(|d| !due(d));
        } else {
            // With a stated duration the ability waits on for the next of the objects it
            // carries (see CR 603.7b), so it triggers for each creature that dies this turn,
            // even those that die at one time. One that carries a single object ends as it
            // fires: that object cannot leave again (see CR 400.7), and a spent ability would
            // still name its source, so its controller would be asked to order two triggers
            // that are alike.
            let several = L::Multiplicity::SUPPORTED && s.multiplicity(left) > 1;
            let lasts = |d: &DelayedTrigger<L>| {
                (several || d.info.carries_group())
                    && trigger::ability(t, &d.of).trigger().is_some_and(|trigger| {
                        trigger.until.is_some()
                            && matches!(trigger.subject, vellum_card::Subject::Carried(_))
                    })
            };
            s.fire_delayed_with(|d| due(d).then_some(d.info), lasts)?;
        }
    }
    Ok(())
}
