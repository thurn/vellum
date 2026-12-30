//! How a card moves in a script: the step a change of zone becomes, the record the card has
//! as it arrives, and its place in the pile it lands on.

use super::Table;
use super::battlefield::change_counters;
use super::build::Builder;
use super::hear::Cause;
use super::{Act, Fact, Subject};
use crate::protocol::ObjectId;
use crate::protocol::{
    Candidate, Counter, CounterView, Facing, GameEvent, ObjectRecord, ObjectView, PaidCost,
    PlayerView, Side, StackItem, Status, TargetRef, Why, ZoneName, ZoneRef,
};

/// The order a view lists an object's counters in.
pub(super) const COUNTERS: [Counter; 6] = [
    Counter::PlusOne,
    Counter::MinusOne,
    Counter::Loyalty,
    Counter::Time,
    Counter::Story,
    Counter::Chorus,
];

pub(super) fn counted(counters: &[CounterView], kind: Counter) -> i64 {
    counters
        .iter()
        .find(|c| c.kind == kind)
        .map_or(0, |c| c.count)
}

/// Sets how many `kind` counters `object` lists, as a view lists them: in order, and none
/// of a kind there are none of. The plate of a permanent with a station symbol counts its
/// charge counters as well.
pub(super) fn set_counters(object: &mut ObjectView, kind: Counter, count: i64) {
    if kind == Counter::Charge
        && let Some(station) = &mut object.station
    {
        station.recount(u64::try_from(count).unwrap_or(0));
    }
    let counters = &mut object.counters;
    counters.retain(|c| c.kind != kind);
    if count > 0 {
        let place = |k: Counter| COUNTERS.iter().position(|&c| c == k);
        let at = counters
            .iter()
            .position(|c| place(c.kind) > place(kind))
            .unwrap_or(counters.len());
        counters.insert(at, CounterView { kind, count });
    }
}

impl Builder<'_> {
    /// A player who leaves a game of more than two takes every object they own with them
    /// ([CR 800.4a](https://yawgatog.com/resources/magic-rules/#R8004a): "When a player leaves
    /// the game, all objects (see rule 109) owned by that player leave the game"). Each of them
    /// fades out where it lies, as a token does when it ceases to exist; the player's region
    /// stays in place.
    pub(super) fn leave(&mut self, player: Side, cause: Option<Subject>) {
        let owned: Vec<(ObjectId, ZoneName)> = (self.table.objects.iter())
            .filter(|(slot, o)| o.owner == player && !self.after.objects.contains_key(slot))
            .map(|(&slot, o)| (slot, o.zone))
            .collect();
        for (slot, from) in owned {
            self.emit(
                Act::Vanish {
                    subject: Subject::Object { slot },
                    from,
                    why: Why::StateBased,
                    object: None,
                    at: None,
                },
                cause,
            );
        }
    }

    /// A library is shuffled: its order is the view's end's, with the cards that leave it
    /// meanwhile on top, where a draw takes them from.
    pub(super) fn shuffle(&mut self, i: usize, player: Side, cause: Option<Subject>) {
        let order = self.library_ahead(player);
        let set_aside: Vec<_> = self.events[i + 1..]
            .iter()
            .map_while(|event| match *event {
                GameEvent::LibraryCardPlacedOnTop { player: who, slot } if who == player => {
                    Some(slot)
                }
                _ => None,
            })
            .collect();
        let fact = if set_aside.is_empty() {
            Fact::Library { player, order }
        } else {
            let owner = self.table.holder(ZoneName::Library, player);
            let cards = order
                .into_iter()
                .filter(|slot| !set_aside.contains(slot))
                .map(|slot| ObjectView::hidden(slot, ZoneName::Library, owner, owner))
                .collect();
            Fact::ShuffledLibrary { player, cards }
        };
        // A copy of an Omen has ceased to exist when the library it was put into is shuffled.
        let cause = cause.filter(|cause| match cause {
            Subject::Object { slot } => self.table.objects.contains_key(slot),
            _ => true,
        });
        self.emit(Act::Set { fact }, cause);
    }

    /// The search result goes back as a card back. The slot's old record belonged to a
    /// different binding of the library and was retired by the shuffle.
    pub(super) fn place_on_library(
        &mut self,
        player: Side,
        slot: ObjectId,
        cause: Option<Subject>,
    ) {
        let zone = ZoneName::Library;
        let owner = self.table.holder(zone, player);
        let object = ObjectView::hidden(slot, zone, owner, owner);
        self.emit(
            Act::Fly {
                from: zone,
                why: Why::Effect,
                object,
                at: None,
                item: None,
                origin: Some(ZoneRef { side: owner, zone }),
            },
            cause,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn zone_change(
        &mut self,
        i: usize,
        slot: ObjectId,
        (from, to): (ZoneName, ZoneName),
        why: Why,
        library_top: Option<bool>,
        still: bool,
        cause: Option<Subject>,
    ) {
        let was = self.table.objects.get(&slot);
        let token = was.is_some_and(|o| o.token);
        // [CR 708.9](https://yawgatog.com/resources/magic-rules/#R7089): "If a face-down
        // permanent or a face-down component of a merged permanent moves from the
        // battlefield to any other zone, its owner must reveal it to all players as they
        // move it." Where it goes to a zone that shows no face, it is held up to be read.
        let unveiled = !public(to)
            && was.is_some_and(|o| o.zone == ZoneName::Battlefield && o.facing == Facing::Down);
        // A token that leaves the battlefield ceases to exist
        // ([CR 704.5d](https://yawgatog.com/resources/magic-rules/#R7045d): "If a token is
        // in a zone other than the battlefield, it ceases to exist"), and a copy of a spell
        // as it leaves the stack: no view has a record of either afterwards.
        let ceases = to == ZoneName::Nowhere
            || (token
                && !matches!(to, ZoneName::Battlefield | ZoneName::Stack)
                && (resolves_into_library(from, to, why) || !self.lingers(i, slot, from, to)));
        if ceases || from == ZoneName::Nowhere {
            if was.is_some() {
                let subject = Subject::Object { slot };
                self.emit(
                    Act::Vanish {
                        subject,
                        from: if ceases { from } else { ZoneName::Nowhere },
                        why: if ceases { why } else { Why::StateBased },
                        object: None,
                        at: None,
                    },
                    cause,
                );
            }
            if ceases {
                return;
            }
        } else if from == to || was.is_some_and(|o| o.zone == to) {
            // A revealed card put back into the library leaves the face-up pile. Other
            // changes within a pile are settled by its order alone.
            if from != ZoneName::Library
                || to != ZoneName::Library
                || !self.revealed.iter().any(|(id, ..)| *id == slot)
            {
                return;
            }
        }
        let Some(mut object) = self.arrived(i, slot, to) else {
            return;
        };
        if resolves_into_library(from, to, why)
            && let Some(was) = self.table.objects.get(&slot)
        {
            // Every player sees which card a resolved Omen puts on the library. The shuffle
            // that follows hides it.
            object = ObjectView::from(ObjectRecord {
                name: was.name.clone(),
                other_face: was.other_face.clone(),
                printing: was.printing,
                ..object.into_record()
            });
        }
        let at = self.landing(&object, library_top);
        let item = (to == ZoneName::Stack).then(|| self.spell(i, slot));
        if to == ZoneName::Stack {
            let after = self.after;
            let place = after
                .stack
                .iter()
                .position(|e| matches!(e.item, StackItem::Spell { slot: s, .. } if s == slot));
            if let Some(below) = place.and_then(|at| at.checked_sub(1)) {
                self.lift_through(below);
            }
        }
        // The permanent a mutating spell merges with takes its new name, power and toughness as
        // the spell leaves the stack, before an ability that triggered on it is put there.
        let merged = (to == ZoneName::Merged)
            .then(|| self.after.objects.get(&object.part_of?))
            .flatten()
            .map(|permanent| rewound(permanent.clone(), &self.events[i + 1..]));
        let host = (from == ZoneName::Nowhere && to == ZoneName::Battlefield)
            .then_some(object.attached_to)
            .flatten();
        self.travel(from, why, object, at, item, still, cause);
        if let Some(permanent) = merged {
            self.record(&permanent);
        }
        if let Some(host) = host {
            self.sync_attached_host(i, host, cause);
        }
        // A discovered card can leave exile at once. Hold up each face in order before the
        // next move takes it to hand or the stack (CR 701.57a). Other cards exiled from a
        // library stay there face up, so they are not held up.
        let discovered = to == ZoneName::Exile && why == Why::Discover && !still;
        if (unveiled || discovered)
            && let Some(object) = self.table.objects.get(&slot).cloned()
        {
            self.showcase(object, cause);
        }
    }

    /// Remember a departing permanent until all of this beat's departures have been written.
    pub(super) fn note_host_departure(&self, index: usize, departed: &mut Vec<(ObjectId, usize)>) {
        if let GameEvent::ZoneChange {
            slot,
            from: ZoneName::Battlefield,
            to,
            ..
        } = self.events[index]
            && to != ZoneName::Battlefield
        {
            departed.push((slot, index));
        }
    }

    /// Return attachments after the beat's simultaneous departures. A return should wait
    /// until its own host has left without delaying another host's departure.
    pub(super) fn return_attachments(&mut self, departed: &mut Vec<(ObjectId, usize)>) {
        if departed.is_empty() {
            return;
        }
        departed.sort_unstable();
        let returning: Vec<_> = self
            .table
            .objects
            .values()
            .filter_map(|card| {
                let host = card.attached_to?;
                let departure = departed
                    .binary_search_by_key(&host, |&(slot, _)| slot)
                    .ok()?;
                let (_, index) = departed[departure];
                let end = self.after.objects.get(&card.slot)?;
                (card.zone == ZoneName::Battlefield
                    && end.zone == ZoneName::Battlefield
                    && end.attached_to.is_none())
                .then(|| (card.slot, self.causes[index].subject()))
            })
            .collect();
        departed.clear();
        for (slot, cause) in returning {
            self.move_attachment(slot, None, cause);
        }
    }

    pub(super) fn move_attachment(
        &mut self,
        slot: ObjectId,
        host: Option<ObjectId>,
        cause: Option<Subject>,
    ) {
        let Some(card) = self.table.objects.get(&slot) else {
            return;
        };
        if card.zone == ZoneName::Battlefield && card.attached_to != host {
            self.emit(
                Act::Fly {
                    from: card.zone,
                    why: Why::Effect,
                    object: ObjectView::from(ObjectRecord {
                        attached_to: host,
                        ..card.clone().into_record()
                    }),
                    at: None,
                    item: None,
                    origin: None,
                },
                cause,
            );
        }
    }

    /// Whether the copy of a spell in `slot`, which event `i` moves from the stack to `to`, is
    /// still shown there after the move.
    ///
    /// A copy of a spell that leaves the stack goes where a card would and ceases to exist
    /// only at the next state-based check ([CR 704.5e]): "If a copy of a spell is in a zone
    /// other than the stack, it ceases to exist." The engine reports no event for that, so
    /// the script usually lets the copy vanish as it leaves the stack. A copy whose effect
    /// first exiles the spell itself is still in exile while the rest of the effect resolves:
    /// later events name it as their cause, and a view drawn at a choice within the effect
    /// lists it in exile. Then the copy moves to that zone as a card does, and the script's
    /// end (`settle.rs`) makes it vanish once a view no longer lists it.
    ///
    /// [CR 704.5e]: https://yawgatog.com/resources/magic-rules/#R7045e
    fn lingers(&self, i: usize, slot: ObjectId, from: ZoneName, to: ZoneName) -> bool {
        let subject = Some(Subject::Object { slot });
        from == ZoneName::Stack
            && (self.after.objects.get(&slot).is_some_and(|o| o.zone == to)
                || self.causes[i + 1..]
                    .iter()
                    .any(|cause| cause.subject() == subject))
    }

    /// Event `i` reveals the card in `slot`
    /// ([CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)): "To reveal a card,
    /// show that card to all players for a brief time." It is held up to be read where it
    /// lies, named as the seat's view comes to name it. A library reveal shows the complete
    /// set in the pile, even if some go to a public zone (`IHPV6yRaFlk` 20:23.0). For other
    /// reveals a card's flight to a public zone shows its face. The seat sees its own library
    /// reveal as a pile too (gh2t8ZP9wXM 35:56), but not a single search result or explored
    /// card. When one effect has both players reveal, as "two target players
    /// each reveal the top card of their library" does, both cards are held up beside each
    /// other. An opposing hand the seat is asked to pick a card from is shown
    /// by that chooser instead ([`choosing`]), and a whole opposing hand revealed with no
    /// chooser stays face up in its row ([`Self::whole_hand`]).
    pub(super) fn reveal(
        &mut self,
        i: usize,
        player: Side,
        slot: ObjectId,
        cause: Option<Subject>,
    ) {
        // The public top stays beside its library. Do not also put it in Revealed Cards.
        // A card drawn before the next view still needs its own reveal.
        if self
            .after
            .objects
            .get(&slot)
            .is_some_and(|o| o.revealed_top)
        {
            return;
        }
        let opposing_hand = (self.table.objects.get(&slot))
            .filter(|o| o.zone == ZoneName::Hand && o.owner != Side::YOU)
            .map(|o| o.owner);
        if opposing_hand.is_some_and(|owner| self.choosing.contains(&owner)) {
            return;
        }
        let hidden_opposing_hand = opposing_hand.is_some();
        let both_reveal = self.events.iter().zip(&self.causes).any(|(event, by)| {
            matches!(*event, GameEvent::Reveal { player: other, .. } if other != player)
                && *by == self.causes[i]
        });
        let public_look = self.heard.public_looks.contains(&i);
        if player == Side::YOU && !hidden_opposing_hand && !both_reveal && !public_look {
            return;
        }
        // Both players already saw the companion. Its flight shows it as it enters the game.
        if self.events[i + 1..].iter().any(|event| {
            matches!(event, GameEvent::ZoneChange { slot: moved, reason: Why::Companion, .. } if *moved == slot)
        }) {
            return;
        }
        let Some(was) = self.table.objects.get(&slot) else {
            // A card revealed by an effect bringing it in first appears in the final view.
            if let Some(object) = self.after.objects.get(&slot).cloned() {
                self.showcase(object, cause);
            }
            return;
        };
        if was.zone == ZoneName::Hand && was.owner == Side::YOU && !public_look {
            return;
        }
        let mut zone = was.zone;
        // Whether an ability goes on the stack before the card moves: a card revealed to pay
        // its own ability's cost, as ninjutsu's "Reveal this card from your hand" (see
        // CR 702.49a), stays in hand while the ability waits, and Arena holds it up in Revealed
        // Cards then (`SswBO8aOOgc 33:09.3`).
        let mut waits = false;
        // Where its next move takes it, and whether the view's end still names this card:
        // a library gives a slot another card when it is shuffled.
        let (mut next, mut kept) = (None, true);
        for event in &self.events[i + 1..] {
            match event {
                GameEvent::Ability { .. } if next.is_none() => waits = true,
                &GameEvent::ZoneChange { slot: s, to, .. } if s == slot => {
                    next.get_or_insert(to);
                    zone = to;
                    kept &= to != ZoneName::Library;
                }
                GameEvent::Draw {
                    slots: Some(slots), ..
                } if slots.contains(&slot) => {
                    next.get_or_insert(ZoneName::Hand);
                    zone = ZoneName::Hand;
                }
                // A shared library is every player's, whoever shuffles it.
                &GameEvent::LibraryShuffled { player } => {
                    kept &= zone != ZoneName::Library
                        || (self.table.shared.is_none() && player != was.owner);
                }
                _ => {}
            }
        }
        if was.zone != ZoneName::Library && next.is_some_and(public) && !waits {
            return;
        }
        // A whole opposing hand a resolving spell or ability reveals, as Cabal Therapy's, stays
        // face up in that hand's row, where the seat reads it from now on. Arena's table keeps
        // no pile of a revealed hand once its effect is over (`3SEgIYXJgdQ` 8:52.0, after
        // Grief), so a card of it that stays in the hand is not also held up. A hand a free
        // mulligan reveals is no effect's, and is held up until it goes back to the library.
        if next.is_none()
            && !public_look
            && matches!(self.causes[i], Cause::Effect { .. })
            && opposing_hand.is_some_and(|owner| self.whole_hand(owner))
        {
            return;
        }
        let end = self.after.objects.get(&slot).filter(|_| kept);
        let (name, other_face) = if let Some(known) = was.name.is_some().then_some(was).or(end)
            && known.name.is_some()
        {
            (known.name.clone(), known.other_face.clone())
        } else if let Some((_, name, other_face)) = self
            .revealed
            .iter()
            .find(|(revealed, _, _)| *revealed == slot)
        {
            (Some(name.clone()), other_face.clone())
        } else {
            return;
        };
        let object = ObjectView::from(ObjectRecord {
            name,
            other_face,
            ..was.clone().into_record()
        });
        self.showcase(object, cause);
    }

    /// Whether this view's events reveal every card in `owner`'s hand, as an effect that has a
    /// player reveal their hand does, and not one card of it.
    fn whole_hand(&self, owner: Side) -> bool {
        let mut hand = (self.table.objects.iter())
            .filter(|(_, o)| o.zone == ZoneName::Hand && o.owner == owner)
            .map(|(&slot, _)| slot)
            .peekable();
        hand.peek().is_some()
            && hand.all(|slot| {
                (self.events.iter())
                    .any(|event| matches!(*event, GameEvent::Reveal { slot: s, .. } if s == slot))
            })
    }

    /// Holds `object` up to be read, if the seat knows its face: what the seat may not see
    /// has no step.
    fn showcase(&mut self, object: ObjectView, cause: Option<Subject>) {
        if object.name.is_some() && object.facing == Facing::Up {
            self.emit(Act::Showcase { object }, cause);
        }
    }

    /// Writes the step that takes `object` from `from` to where its record puts it, with the
    /// verb that move has (the table of changes on by-w8gv.21.8, from Arena).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn travel(
        &mut self,
        from: ZoneName,
        why: Why,
        object: ObjectView,
        at: Option<u16>,
        item: Option<StackItem>,
        still: bool,
        cause: Option<Subject>,
    ) {
        let to = object.zone;
        // Both halves have already left the battlefield. Only the combined permanent
        // returns from exile (fHeENCeDvdA 10:41). Keep its other card for a later split
        // without sending it on a second flight after the ability has resolved.
        if from == ZoneName::Exile && to == ZoneName::Merged {
            self.emit(
                Act::Set {
                    fact: Fact::Object { object },
                },
                cause,
            );
            return;
        }
        let subject = Subject::Object { slot: object.slot };
        let own_spell_back = to == ZoneName::Hand && object.owner == Side::YOU;
        // A permanent put into a library is at the library face up within a frame and
        // slips in, with no ash or vortex where it was (TbrYIs2juCw 1:09:04.55, jD7VqaT8VC8
        // 23:05.50): it appears there.
        let to_library = from == ZoneName::Battlefield && to == ZoneName::Library;
        let goes = match from {
            ZoneName::Nowhere => false,
            _ if to == ZoneName::Stack || to == ZoneName::Battlefield => false,
            // An airbent card is lifted by the wind and flies to where it lies in exile, from
            // the battlefield and from the stack alike (`VD56jU2JIbo` 9:12.9, 9:38.0).
            _ if to == ZoneName::Exile && why == Why::Airbent => false,
            // A creature returned to pay for the spell flies to its owner's hand (UI Conventions,
            // "Web-slinging", and CR 702.196a, "returning a creature you control to its owner's
            // hand"). A return caused by a spell or ability still vanishes in place.
            ZoneName::Battlefield if to == ZoneName::Hand => {
                !(matches!(cause, Some(Subject::Player { .. }))
                    && self.table.top_spell_costs().iter().any(|cost| {
                        matches!(
                            cost,
                            PaidCost::WebSlinging | PaidCost::BeamMeUp | PaidCost::Sneak
                        )
                    }))
            }
            ZoneName::Battlefield => !to_library,
            _ if resolves_into_library(from, to, why) => false,
            // A resolving spell can leave a card in exile for a later cast, as rebound
            // does. Show both players where the card went before the next choice.
            // A flashback, jump-start or beam me up cost instead exiles the spent spell.
            ZoneName::Stack if to == ZoneName::Exile && why == Why::Resolve => {
                self.table.stack.iter().any(|entry| {
                    matches!(&entry.item, StackItem::Spell { slot, paid, .. }
                    if *slot == object.slot && paid.iter().any(|cost| {
                        matches!(cost, PaidCost::Flashback | PaidCost::JumpStart | PaidCost::BeamMeUp)
                    }))
                })
            }
            ZoneName::Stack => !own_spell_back,
            _ => still && to == ZoneName::Library,
        };
        // An object not yet on the table (such as a copy of a card created in exile and cast)
        // has no prior pose to fly from, so it appears at its destination like a token.
        let new = !self.table.objects.contains_key(&object.slot);
        let act = if goes {
            Act::Vanish {
                subject,
                from,
                why,
                object: Some(object),
                at,
            }
        } else if why != Why::Companion
            && (from == ZoneName::Nowhere || new || to_library || (still && to != ZoneName::Stack))
        {
            Act::Appear {
                from,
                why,
                object,
                at,
                item,
            }
        } else {
            Act::Fly {
                from,
                why,
                object,
                at,
                item,
                origin: None,
            }
        };
        self.emit(act, cause);
    }

    /// The record of the object in `slot` once event `i` has put it in `to`: the view's, as
    /// it was before the events still to come, where the object ends there; else what the
    /// seat knows of the card, in that zone.
    fn arrived(&self, i: usize, slot: ObjectId, to: ZoneName) -> Option<ObjectView> {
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
    fn owner_after(&self, i: usize, base: &ObjectView, to: ZoneName) -> Side {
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
    fn landing(&self, object: &ObjectView, library_top: Option<bool>) -> Option<u16> {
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
    fn spell(&self, i: usize, slot: ObjectId) -> StackItem {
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
                x: 0,
                paid: Vec::new(),
                taps_to_pay: None,
                count: 1,
            })
    }
}

/// The owners of the opposing hands that `view`'s decision asks the viewer to pick a card
/// from, as Thoughtseize and Thought-Knot Seer ask their controller. The chooser lays out the
/// whole revealed hand, so the Revealed Cards pile does not hold it up as well: Arena's
/// caster sees the hand only in "Choose One", and no pile is left once the pick is made
/// (`3SEgIYXJgdQ` 6:32.0 and 8:38.0, `SswBO8aOOgc` 28:06.0).
pub(super) fn choosing(view: &PlayerView, after: &Table) -> Vec<Side> {
    let Status::Deciding { decision } = &view.status else {
        return Vec::new();
    };
    let mut owners: Vec<Side> = Vec::new();
    for candidate in &decision.candidates {
        let Candidate::Object { slot } = candidate.option else {
            continue;
        };
        if let Some(object) = after.objects.get(&slot)
            && object.zone == ZoneName::Hand
            && object.owner != Side::YOU
            && !owners.contains(&object.owner)
        {
            owners.push(object.owner);
        }
    }
    owners
}

/// Whether a move is a resolved Omen's into its owner's library
/// ([CR 721.3d](https://yawgatog.com/resources/magic-rules/#R7213d): "As an Omen spell resolves,
/// its controller shuffles it into its owner's library"). It flies there face up and lands
/// before the shuffle, though a copy of one, which is no card, ceases to exist as it leaves the
/// stack. Other resolved spells fade from the stack (`SsXhLYvN2gk` 43:27.15).
fn resolves_into_library(from: ZoneName, to: ZoneName, why: Why) -> bool {
    from == ZoneName::Stack && to == ZoneName::Library && why == Why::Resolve
}

/// Whether every player sees the faces of the cards in `zone`
/// ([CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002)): "Public zones are zones
/// in which all players can see the cards' faces, except for those cards that some rule or
/// effect specifically allow to be face down. Graveyard, battlefield, stack, exile, ante,
/// and command are public zones."
fn public(zone: ZoneName) -> bool {
    matches!(
        zone,
        ZoneName::Battlefield
            | ZoneName::Stack
            | ZoneName::Graveyard
            | ZoneName::Exile
            | ZoneName::Ante
    )
}

/// `object`, a record from the view's end, as it was before the events of `later`.
fn rewound(mut object: ObjectView, later: &[GameEvent]) -> ObjectView {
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
