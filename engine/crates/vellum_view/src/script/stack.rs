//! The stack in a script: the builder follows it by the engine's names. An ability
//! goes on the stack as the engine says it arrived and leaves as the engine says it left
//! ([`Move`]), a spell with its card; an event that announces an ability, pays for one or
//! is one's effect names it ([`Cause::entry`]), and nothing here tells two entries apart by
//! what they look like. What is staged apart from the engine's order is said where it is: an
//! ability a view held back, and a trigger lifting out of a permanent that is leaving.

use super::build::{Builder, activator};
use super::hear::{Cause, Copied, Move, SourceStats};
use super::staging::Told;
use super::{Act, Fact, Subject};
use crate::protocol::{
    GameEvent, ObjectId, ObjectView, PowerToughness, Side, StackItem, Why, ZoneName,
};

/// An ability the engine said arrived on the stack, which no view has shown: the opponent's,
/// while its cost is being paid (`hold_back_activation_being_paid`).
#[derive(Clone, Debug)]
pub(super) struct Held {
    id: u32,
    item: StackItem,
    cause: Option<Subject>,
}

/// Only the caster can inspect the card behind this spell. A name made public later
/// in the script must not show on the way to the stack ([CR 708.5]: "At any time,
/// you may look at a face-down spell you control on the stack").
///
/// [CR 708.5]: https://yawgatog.com/resources/magic-rules/#R7085
pub(super) fn face_down(spell: &ObjectView, base: &ObjectView, owner: Side) -> ObjectView {
    let mut object = spell.clone();
    object.owner = owner;
    object.token = base.token;
    if spell.controller == Side::YOU {
        object.name.clone_from(&base.name);
        object.other_face.clone_from(&base.other_face);
        object.printing = base.printing;
    }
    object
}

impl Builder<'_> {
    /// The copy of a spell that event `i` puts on the stack in `slot`, as it arrived there:
    /// the first such arrival after the event.
    pub(super) fn copy(&self, i: usize, slot: ObjectId) -> Option<&Copied> {
        self.heard
            .copies
            .iter()
            .find(|(before, copy)| *before > i && copy.record.slot == slot)
            .map(|(_, copy)| copy)
    }

    pub(super) fn show_modes(&mut self, i: usize, slot: ObjectId, cause: Option<Subject>) {
        // If the cast and resolution share a view, the final card is already off
        // the stack. Show its choices for the same interval as its targets.
        if let Some((_, modes)) = self.heard.modes.iter().find(|(event, _)| *event == i)
            && let Some(object) = self.table.objects.get(&slot)
            && object.text.as_ref() != Some(modes)
        {
            let mut object = object.clone();
            object.text = Some(modes.clone());
            self.emit(
                Act::Set {
                    fact: Fact::Object { object },
                },
                cause,
            );
        }
    }

    /// Whether the table's stack holds `subject`.
    pub(super) fn stacked(&self, subject: Subject) -> bool {
        self.table.stack.iter().any(|e| e.subject() == subject)
    }

    /// Whether this script shows the ability `id`: the view's stack has it, or it leaves the
    /// stack before the view, having been there to be seen. One removed as it was being put
    /// there never was
    /// ([CR 603.3d](https://yawgatog.com/resources/magic-rules/#R6033d): "If a choice is
    /// required when the triggered ability goes on the stack but no legal choices can be made
    /// for it ... the ability is simply removed from the stack."), which is its controller's
    /// doing and no effect's.
    fn shows(&self, id: u32) -> bool {
        let subject = Subject::Ability { id };
        self.after.stack.iter().any(|e| e.subject() == subject)
            || self.moves.iter().any(|(_, m)| {
                matches!(*m, Move::Departure { id: left, cause, .. }
                    if left == id && !matches!(cause, Cause::Player { .. }))
            })
    }

    /// Arena clears the trigger before its token appears and the Equipment moves onto
    /// it (`UrGalw_f35w` 39:07.5–39:08.5, `WQiYBv23buw` 22:22.0–22:23.0). Keep the trigger
    /// while the controller is still choosing a host. Only a completed resolution has
    /// both the attachment and the departure in this update.
    fn finish_before_token(&mut self, i: usize, token: ObjectId, id: u32) {
        let cause = self.causes[i];
        let Some(entry) = self.table.stack.last().filter(|entry| entry.id == Some(id)) else {
            return;
        };
        let StackItem::Ability {
            source: Some(slot),
            triggered: true,
            ..
        } = entry.item
        else {
            return;
        };
        let Some(&(end, ref departure)) = self.moves.iter().find(|(at, movement)| {
            *at > i
                && matches!(movement, Move::Departure { id: left, cause: by, .. }
                if *left == id && *by == cause)
        }) else {
            return;
        };
        if !self.events[i + 1..end]
            .iter()
            .zip(&self.causes[i + 1..end])
            .any(|(event, by)| {
                *by == cause
                    && matches!(*event, GameEvent::Attached { slot: gear, host }
                if gear == slot && host == token)
            })
        {
            return;
        }
        // The Equipment on the battlefield remains the visible source of these steps.
        // The normal walk ignores a departure once that entry has gone.
        self.stack_move(departure);
        for by in &mut self.causes[i..end] {
            if *by == cause {
                *by = Cause::Object {
                    slot,
                    entry: Some(Subject::Ability { id }),
                };
            }
        }
    }

    /// An ability arrives on the stack or leaves it, as the engine said.
    pub(super) fn stack_move(&mut self, moved: &Move) {
        match *moved {
            Move::Arrival {
                id,
                ref item,
                cause,
                ..
            } => {
                let cause = cause.subject();
                if self.stacked(Subject::Ability { id }) {
                    return;
                }
                let item = item.clone();
                if self.shows(id) {
                    self.lift(id, item, cause);
                } else {
                    self.held.push(Held { id, item, cause });
                }
            }
            Move::Departure {
                id,
                cause,
                source_stats,
            } => {
                let subject = Subject::Ability { id };
                self.held.retain(|held| held.id != id);
                if !self.stacked(subject) {
                    return;
                }
                // It resolved, or something else took it off the stack: it was countered.
                let resolved = cause
                    == (Cause::Effect {
                        entry: Some(subject),
                    });
                let why = if resolved { Why::Resolve } else { Why::Effect };
                self.open = false;
                self.emit(
                    Act::Vanish {
                        subject,
                        from: ZoneName::Stack,
                        why,
                        object: None,
                        at: None,
                    },
                    cause.subject(),
                );
                self.open = false;
                if resolved && let Some((slot, stats)) = source_stats {
                    self.show_source_stats(id, slot, stats);
                }
            }
        }
    }

    /// Show the source's new stats before the spell underneath resolves. Waiting for
    /// `settle` can show that spell entering the battlefield or dealing damage first
    /// when both resolutions share an update (Arena, `K4pLirrqGmg` 43:49 and 1:21:14).
    /// Of several abilities that change one source in an update, each shows the numbers it
    /// leaves, if together they lead to those the view has.
    fn show_source_stats(&mut self, id: u32, slot: ObjectId, stats: SourceStats) {
        let (Some(now), Some(end)) = (self.table.objects.get(&slot), self.after.objects.get(&slot))
        else {
            return;
        };
        if now.zone != ZoneName::Battlefield || end.zone != ZoneName::Battlefield {
            return;
        }
        let pt = match (stats, now.pt, end.pt) {
            (SourceStats::Bonus(..) | SourceStats::Times(..), Some(from), Some(to)) => {
                let left = changed(from, stats);
                let last = self
                    .later_stats(id, slot)
                    .fold(left, |pt, stats| changed(pt?, stats));
                if last != Some(to) {
                    return;
                }
                left
            }
            (SourceStats::Creature(true), None, Some(_))
            | (SourceStats::Creature(false), Some(_), None) => end.pt,
            _ => return,
        };
        let mut object = now.clone();
        if matches!(stats, SourceStats::Creature(_)) {
            object.types.clone_from(&end.types);
            object.copy_pt = end.copy_pt;
        }
        object.pt = pt;
        self.emit(
            Act::Count {
                tally: super::Tally::Stats { object },
            },
            None,
        );
        self.open = false;
    }

    /// The changes to the permanent in `slot` by its own abilities that resolve after the ability
    /// `id` in this update, in order.
    fn later_stats(&self, id: u32, slot: ObjectId) -> impl Iterator<Item = SourceStats> {
        let departs = move |m: &Move| matches!(*m, Move::Departure { id: left, .. } if left == id);
        (self.moves.iter().map(|(_, m)| m))
            .skip_while(move |m| !departs(m))
            .skip(1)
            .filter_map(move |m| match *m {
                Move::Departure {
                    id,
                    cause:
                        Cause::Effect {
                            entry: Some(Subject::Ability { id: by }),
                        },
                    source_stats: Some((of, stats)),
                } if by == id && of == slot => Some(stats),
                _ => None,
            })
    }

    /// The ability `id` as this script first shows it: as an event of the script goes on to
    /// announce it, or as the view's stack has it, or else as `item`, as it arrived.
    fn announced(&self, id: u32, item: StackItem) -> StackItem {
        let subject = Some(Subject::Ability { id });
        let announced = self
            .events
            .iter()
            .zip(&self.causes)
            .find_map(|(e, cause)| match e {
                GameEvent::Ability { item, .. } if cause.entry() == subject => Some(item),
                _ => None,
            });
        let shown = self
            .after
            .stack
            .iter()
            .find(|e| Some(e.subject()) == subject)
            .map(|e| &e.item);
        announced.or(shown).cloned().unwrap_or(item)
    }

    /// Has the ability `id`, `item`, say the speed it raises its controller's to in this script,
    /// if it resolves in it. The item is read from the state the view shows, in which the speed
    /// has risen already, so it would say the speed after that one.
    fn raised_to(&self, id: u32, item: &mut StackItem) {
        let StackItem::Ability {
            speed: Some(raised),
            ..
        } = item
        else {
            return;
        };
        let changed =
            (self.events.iter().zip(&self.causes)).find_map(|(event, cause)| match event {
                GameEvent::SpeedChanged { speed, .. }
                    if cause.entry() == Some(Subject::Ability { id }) =>
                {
                    Some(*speed)
                }
                _ => None,
            });
        *raised = changed.unwrap_or(*raised);
    }

    /// Puts the ability `id` on the stack, in a beat of its own.
    pub(super) fn lift(&mut self, id: u32, item: StackItem, cause: Option<Subject>) {
        let mut item = self.announced(id, item);
        self.raised_to(id, &mut item);
        self.emerge(id, item, cause);
    }

    /// Puts the supplied stack item on screen without replacing it with an event's record.
    pub(super) fn emerge(&mut self, id: u32, item: StackItem, cause: Option<Subject>) {
        self.held.retain(|held| held.id != id);
        self.open = false;
        self.emit(Act::Emerge { id, item, at: None }, cause);
        self.open = false;
    }

    /// The cause an ability the view's stack has goes on the stack with, where no arrival of
    /// this script says: the one it was held with, or its activator.
    pub(super) fn lifter(&self, id: u32, item: &StackItem) -> Option<Subject> {
        let held = self.held.iter().find(|held| held.id == id);
        held.map_or_else(|| activator(item), |held| held.cause)
    }

    /// Puts on the stack, each in a beat of its own, the abilities the view's stack has up
    /// to its entry `through` that the table lacks: what goes on above one must find it
    /// there.
    pub(super) fn lift_through(&mut self, through: usize) {
        let after = self.after;
        for entry in after.stack.iter().take(through + 1) {
            if let Some(id) = entry.id
                && !self.stacked(entry.subject())
            {
                let arrives = self.moves.iter().find_map(|(_, m)| match *m {
                    Move::Arrival { id: i, cause, .. } if i == id => Some(cause.subject()),
                    _ => None,
                });
                let cause = arrives.unwrap_or_else(|| self.lifter(id, &entry.item));
                self.lift(id, entry.item.clone(), cause);
            }
        }
    }

    /// Before the permanents that leave in the beat event `i` begins: the triggered
    /// abilities that come out of them lift first, though the engine puts them on the stack
    /// afterwards
    /// ([CR 603.3](https://yawgatog.com/resources/magic-rules/#R6033): "the next time a
    /// player would receive priority"): an ability lifts out of a permanent that is leaving
    /// before that goes (Arena, `I3Te0m1bBFw 26:56.75`).
    pub(super) fn lift_ahead(&mut self, i: usize, told: &[Told]) {
        let after = self.after;
        let end = (i + 1..told.len())
            .find(|&j| !told[j].together)
            .unwrap_or(told.len());
        let leaving: Vec<ObjectId> = self.events[i..end]
            .iter()
            .filter_map(|event| match *event {
                GameEvent::ZoneChange {
                    slot,
                    from: ZoneName::Battlefield,
                    to,
                    ..
                } if to != ZoneName::Battlefield => Some(slot),
                _ => None,
            })
            .collect();
        if leaving.is_empty() {
            return;
        }
        let from_leaving = |item: &StackItem| {
            matches!(item, StackItem::Ability { source: Some(source), triggered: true, .. }
                if leaving.contains(source))
        };
        // A dies trigger lifts before its source leaves. Exploit needs the sacrifice
        // first, even when the source sacrificed itself. Anything stacked above the
        // payoff must wait for it too, since lift_through brings up the whole stack.
        let mut through = None;
        for (at, entry) in after.stack.iter().enumerate() {
            if !from_leaving(&entry.item) || self.stacked(entry.subject()) {
                continue;
            }
            if self.moves.iter().any(|(_, movement)| {
                matches!(movement, Move::Arrival { id, after_sacrifice: true, .. }
                    if entry.id == Some(*id))
            }) {
                break;
            }
            through = Some(at);
        }
        if let Some(through) = through {
            self.lift_through(through);
        }
        // A trigger can finish before the next view and appear only in this script's moves.
        // Its arrival immediately after the departure still lifts from its battlefield pose.
        for (before, movement) in self.moves {
            if *before > end {
                break;
            }
            if let Move::Arrival {
                id,
                item,
                cause,
                after_sacrifice,
            } = movement
                && *before > i
                && from_leaving(item)
                && self.shows(*id)
                && !self.stacked(Subject::Ability { id: *id })
            {
                if *after_sacrifice {
                    break;
                }
                self.lift(*id, item.clone(), cause.subject());
            }
        }
    }

    /// Show a held ability before its first effect, and clear a completed attachment
    /// trigger before the token and Equipment move.
    pub(super) fn stage_ability(&mut self, i: usize) {
        let cause = self.causes[i];
        let Some(Subject::Ability { id }) = cause.entry() else {
            return;
        };
        if self.shows(id)
            && let Some(at) = self.held.iter().position(|held| held.id == id)
        {
            let held = self.held.remove(at);
            self.lift(id, held.item, held.cause);
        }
        if matches!(cause, Cause::Effect { .. })
            && let GameEvent::ZoneChange {
                slot,
                from: ZoneName::Nowhere,
                to: ZoneName::Battlefield,
                ..
            } = self.events[i]
        {
            self.finish_before_token(i, slot, id);
        }
    }

    /// An event says the ability `said` names was activated, or put on the stack with its
    /// targets: it is as the event has it, on the stack by now unless the views held it back.
    pub(super) fn announce(&mut self, item: &StackItem, said: Cause) {
        let Some(subject @ Subject::Ability { id }) = said.entry() else {
            return;
        };
        let cause = said.subject();
        match self.table.stack.iter().find(|e| e.subject() == subject) {
            Some(entry) if entry.item != *item => {
                let item = item.clone();
                let fact = Fact::Item { subject, item };
                self.emit(Act::Set { fact }, cause);
            }
            Some(_) => {}
            None => {
                let after = self.after;
                let at = after.stack.iter().position(|e| e.subject() == subject);
                if let Some(below) = at.and_then(|at| at.checked_sub(1)) {
                    self.lift_through(below);
                }
                self.lift(id, item.clone(), cause);
            }
        }
        let controller = match *item {
            StackItem::Ability { controller, .. } => controller,
            StackItem::Spell { .. } => return,
        };
        if let Some(Subject::Player { player }) = activator(item)
            && self.drains(player)
        {
            self.drain(player, subject, cause);
        }
        self.dwell(controller, subject);
    }
}

/// `pt` after an ability changes it as `stats` says, or none where that does not give numbers.
fn changed(pt: PowerToughness, stats: SourceStats) -> Option<PowerToughness> {
    let (power, toughness) = match stats {
        SourceStats::Bonus(power, toughness) => (
            pt.power.checked_add(i64::from(power))?,
            pt.toughness.checked_add(i64::from(toughness))?,
        ),
        SourceStats::Times(power, toughness) => (
            pt.power.checked_mul(i64::from(power))?,
            pt.toughness.checked_mul(i64::from(toughness))?,
        ),
        SourceStats::Creature(_) => return None,
    };
    Some(PowerToughness { power, toughness })
}
