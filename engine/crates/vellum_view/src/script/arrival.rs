//! Where a card arrives: its record in the zone an event puts it in, its place there, and the
//! other cards of a merged permanent, which arrive with it.

use super::Subject;
use super::battlefield::change_counters;
use super::build::Builder;
use super::hear::Cause;
use crate::protocol::{
    GameEvent, ObjectId, ObjectRecord, ObjectView, Side, StackItem, TargetRef, Why, ZoneName,
};

impl Builder<'_> {
    /// Moves the other cards of the merged permanent in `host`, which event `i` moves from the
    /// battlefield to `to`, in the same beat ([CR 731.3]): "If a merged permanent leaves the
    /// battlefield, one permanent leaves the battlefield and each of the individual components
    /// are put into the appropriate zone." The engine reports the permanent's move alone.
    /// Whether there were any.
    ///
    /// A card can go elsewhere than its permanent, as a commander does whose owner chose the
    /// command zone over a hand or library ([CR 903.9c]). The view's end says where, unless a
    /// later event moves the card on.
    ///
    /// They go from the lowest up in the order that `owner` arranged them in the graveyard
    /// ([CR 731.3a]), so that none has to move again there.
    ///
    /// [CR 731.3]: https://yawgatog.com/resources/magic-rules/#R7313
    /// [CR 731.3a]: https://yawgatog.com/resources/magic-rules/#R7313a
    /// [CR 903.9c]: https://yawgatog.com/resources/magic-rules/#R9039c
    #[allow(clippy::too_many_arguments)]
    pub(super) fn part_pile(
        &mut self,
        i: usize,
        host: ObjectId,
        owner: Side,
        to: ZoneName,
        why: Why,
        still: bool,
        cause: Option<Subject>,
    ) -> bool {
        let mut cards: Vec<ObjectId> = (self.table.objects.values())
            .filter(|o| o.zone == ZoneName::Merged && o.part_of == Some(host))
            .map(|o| o.slot)
            .collect();
        let graveyard = &self.after.piles(owner).graveyard;
        cards.sort_unstable_by_key(|&card| (graveyard.iter().position(|&s| s == card), card));
        for &card in &cards {
            let moves_on = self.events[i + 1..]
                .iter()
                .any(|event| matches!(event, GameEvent::ZoneChange { slot, .. } if *slot == card));
            let end = (self.after.objects.get(&card).filter(|_| !moves_on)).map(|o| o.zone);
            let goes = match end {
                // It is on its way back, and first went where its permanent did.
                None | Some(ZoneName::Merged | ZoneName::Battlefield | ZoneName::Stack) => to,
                Some(zone) => zone,
            };
            self.zone_change(i, card, (ZoneName::Merged, goes), why, None, still, cause);
        }
        !cards.is_empty()
    }

    /// Where `object` joins its owner's graveyard, below the cards there that the view's end has
    /// above it: none when it goes on top.
    pub(super) fn graveyard_place(&self, object: &ObjectView) -> Option<u16> {
        let end = &self.after.piles(object.owner).graveyard;
        let place = |slot: ObjectId| end.iter().position(|&s| s == slot);
        let own = place(object.slot)?;
        let now = &self.table.piles(object.owner).graveyard;
        let at = (now.iter()).position(|&slot| place(slot).is_some_and(|at| at > own))?;
        u16::try_from(at).ok()
    }

    /// The record of the object in `slot` once event `i` has put it in `to`: the view's, as
    /// it was before the events still to come, where the object ends there; else what the
    /// seat knows of the card, in that zone.
    pub(super) fn arrived(&self, i: usize, slot: ObjectId, to: ZoneName) -> Option<ObjectView> {
        let later = &self.events[i + 1..];
        let moves = |e: &GameEvent| match e {
            GameEvent::ZoneChange { slot: s, .. } => *s == slot,
            GameEvent::Draw {
                slots: Some(slots), ..
            } => slots.contains(&slot),
            _ => false,
        };
        let was = self.table.objects.get(&slot);
        let end = self.after.objects.get(&slot);
        if let Some(end) = end
            && end.zone == to
            && !later.iter().any(moves)
        {
            return Some(rewound(end.clone(), later));
        }
        if to == ZoneName::Stack
            && was.is_none()
            && let Some(copy) = self.copy(i, slot)
        {
            return Some(copy.record.clone());
        }
        let base = was.or(end)?;
        let owner = self.owner_after(i, base, to);
        if to == ZoneName::Stack
            && let Some((_, spell)) = self.heard.face_down_spells.iter().find(|(before, spell)| {
                spell.slot == slot && *before > i && !self.events[i + 1..*before].iter().any(moves)
            })
        {
            return Some(super::stack::face_down(spell, base, owner));
        }
        // A library gives a slot another card when it is shuffled: what the view's end
        // calls the slot is then no name for this one.
        let reshuffled = later.iter().any(|e| {
            matches!(
                *e,
                GameEvent::ZoneChange { slot: s, from, to, .. }
                    if s == slot && (from == ZoneName::Library || to == ZoneName::Library)
            )
        });
        let identity = match to {
            ZoneName::Library => None,
            ZoneName::Hand if owner != Side::YOU => Some(base),
            _ if base.name.is_some() => Some(base),
            _ => end.filter(|_| !reshuffled),
        };
        let controller = if matches!(to, ZoneName::Stack | ZoneName::Battlefield) {
            base.controller
        } else {
            owner
        };
        Some(ObjectView::from(ObjectRecord {
            name: identity.and_then(|o| o.name.clone()),
            other_face: identity.and_then(|o| o.other_face.clone()),
            printing: identity.and_then(|o| o.printing),
            token: base.token,
            count: base.count,
            ..ObjectView::hidden(slot, to, controller, owner).into_record()
        }))
    }

    /// The owner of the card whose record is `base` once event `i` has put it in `to`. A card
    /// in a shared library or graveyard has none, and its record names one fixed side
    /// ([`Table::holder`](super::Table::holder)); the engine makes the player who takes a card
    /// out of one its owner. Who that is: the owner the view's end names, where the card ends
    /// out of the shared piles, else the player the event names or acts for.
    pub(super) fn owner_after(&self, i: usize, base: &ObjectView, to: ZoneName) -> Side {
        let shares = |zone| self.table.shares(zone);
        if shares(to) || !shares(base.zone) {
            return self.table.holder(to, base.owner);
        }
        let end = self.after.objects.get(&base.slot);
        end.filter(|o| !shares(o.zone))
            .map(|o| o.owner)
            .or_else(|| self.actor(i))
            .unwrap_or(base.owner)
    }

    /// The player event `i` names as acting, or whose action or spell or ability caused it.
    pub(super) fn actor(&self, i: usize) -> Option<Side> {
        match self.events[i] {
            GameEvent::Draw { player, .. }
            | GameEvent::LibraryShuffled { player }
            | GameEvent::Scry { player, .. }
            | GameEvent::Surveil { player, .. }
            | GameEvent::TopOrBottom { player, .. }
            | GameEvent::ValueChosen { player, .. }
            | GameEvent::JoinedPayment { player, .. }
            | GameEvent::PrizeClaimed { player }
            | GameEvent::Reveal { player, .. } => return Some(player),
            _ => {}
        }
        let controller = |subject: Subject| match subject {
            Subject::Player { player } => Some(player),
            Subject::Object { slot } => self.table.objects.get(&slot).map(|o| o.controller),
            Subject::Ability { .. } => self.table.stack.iter().find_map(|e| match e.item {
                StackItem::Ability { controller, .. } if e.subject() == subject => Some(controller),
                _ => None,
            }),
        };
        match self.causes[i] {
            Cause::Rules => None,
            Cause::Player { player, .. } => Some(player),
            Cause::Effect { entry } => entry.and_then(controller),
            Cause::Object { slot, .. } => controller(Subject::Object { slot }),
        }
    }

    /// A commander returns to its place in object ID order. A library card lands at the
    /// bottom if the event says so, else where the view's end has it, counted from the top.
    pub(super) fn landing(&self, object: &ObjectView, library_top: Option<bool>) -> Option<u16> {
        if object.zone == ZoneName::Command {
            let order = &self.table.player(object.owner).command;
            let at = order.iter().position(|&slot| slot > object.slot)?;
            return u16::try_from(at).ok();
        }
        if object.zone != ZoneName::Library {
            return None;
        }
        if library_top == Some(false) {
            return Some(0);
        }
        let end = &self.after.piles(object.owner).library;
        let now = &self.table.piles(object.owner).library;
        let others = now.iter().filter(|&&s| s != object.slot).count();
        let place = end.iter().position(|&s| s == object.slot)?;
        let at = others.checked_sub(end.len() - 1 - place)?;
        (at < others).then(|| u16::try_from(at).ok()).flatten()
    }

    /// The spell the card in `slot` becomes as event `i` puts it on the stack: as its cast
    /// goes on to announce it, as a copy arrived, or as the view's stack has it, or with
    /// nothing chosen yet.
    pub(super) fn spell(&self, i: usize, slot: ObjectId) -> StackItem {
        let announced = self.events[i + 1..].iter().find_map(|e| match e {
            GameEvent::Cast { slot: s, item, .. } if *s == slot => Some(item),
            _ => None,
        });
        let shown = self
            .after
            .stack
            .iter()
            .map(|e| &e.item)
            .find(|item| matches!(item, StackItem::Spell { slot: s, .. } if *s == slot));
        let copied = self.copy(i, slot).map(|copy| &copy.item);
        announced
            .or(copied)
            .or(shown)
            .cloned()
            .unwrap_or_else(|| StackItem::Spell {
                slot,
                targets: Vec::new(),
                x: Some(0),
                paid: Vec::new(),
                taps_to_pay: None,
                count: 1,
            })
    }
}

/// `object`, a record from the view's end, as it was before the events of `later`.
pub(super) fn rewound(mut object: ObjectView, later: &[GameEvent]) -> ObjectView {
    let slot = object.slot;
    for event in later.iter().rev() {
        match event {
            // A stack created and split in this view arrived with all its tokens.
            GameEvent::TokenSplit { from, count, .. } if *from == slot => {
                object.count = object.count.saturating_add(*count);
            }
            GameEvent::Tap { slot: s } if *s == slot => object.tapped = false,
            GameEvent::Untap { slot: s } if *s == slot => object.tapped = true,
            &GameEvent::CountersAdded {
                slot: s,
                counter,
                amount,
                action: _,
            } if s == slot => change_counters(
                &mut object,
                counter,
                -i64::try_from(amount).unwrap_or(i64::MAX),
            ),
            &GameEvent::CountersRemoved {
                slot: s,
                counter,
                amount,
            } if s == slot => change_counters(
                &mut object,
                counter,
                i64::try_from(amount).unwrap_or(i64::MAX),
            ),
            GameEvent::Damage {
                to: TargetRef::Object { slot: s },
                amount,
                ..
            } if *s == slot => {
                object.damage = object
                    .damage
                    .saturating_sub(i64::try_from(*amount).unwrap_or(i64::MAX))
                    .max(0);
            }
            GameEvent::GainControl { slot: s, .. } if *s == slot => {
                object.controller = object.owner;
            }
            GameEvent::Attack { attackers, .. } if attackers.contains(&slot) => {
                object.combat = None;
            }
            // An instruction attaches it later, so it has a move onto its host still to show.
            GameEvent::Attached { slot: s, .. } if *s == slot => object.attached_to = None,
            _ => {}
        }
    }
    object
}
