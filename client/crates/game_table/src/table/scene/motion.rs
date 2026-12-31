//! What moves on the table while a script plays (`Motion`), and when a card takes a step's
//! record and resting place (`Turn`).

use vellum_protocol::protocol::{
    ObjectId, ObjectView, PaidCost, PlayerView, Side, StackItem, ZoneName,
};
use vellum_protocol::script::{Act, Fact};

use game_art::faces::stack_spell_x;

use super::{Objects, SceneObject};
use crate::table::Place;
use kit_base::pose::Pose;
use kit_space::arrange::row::MOST_PILE_STEPS;
use kit_space::motion::Track;

/// What moves while a script plays: a track for each object that moves, by slot, and for each
/// ability that moves, by number; the time on the script's clock; and the scene objects at
/// rest in the view the script leads to.
#[derive(Clone, Copy, Debug)]
pub struct Motion<'a> {
    pub tracks: &'a [Track],
    /// Sorted by number.
    pub ability_tracks: &'a [(u32, Track)],
    pub t: u64,
    /// The objects and resting places in the view the script leads to.
    pub finals: &'a Objects,
    pub view: &'a PlayerView,
    /// When cards and abilities change records, sorted by key and then time.
    pub turns: &'a [Turn],
    /// Pile counts applied as steps change where cards are drawn.
    pub pile_counts: &'a [PileCount],
    /// The zones the script's steps put cards in, and when, sorted by slot and then time
    /// (`ZoneChange`).
    pub zones: &'a [ZoneChange],
    /// The card whose track starts where the pointer released it.
    pub pointer_handoff: Option<usize>,
}

/// A step of the script begins to put the card in `slot` into `zone` at `at` on the script's
/// clock, or, with no `zone`, takes it out of the game, as a token that leaves the battlefield
/// is. `step` is the number of the step. While a script plays, the record a card is drawn with
/// may already be the one the script leads to: a spell cast and resolved in one script waits on
/// the stack with its graveyard record. These say where the card is between the two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneChange {
    pub slot: usize,
    pub at: u64,
    pub step: usize,
    pub zone: Option<ZoneName>,
    /// The player whose Attraction deck the card comes from.
    pub opened_by: Option<Side>,
}

impl ZoneChange {
    pub fn order(&self) -> (usize, u64, usize) {
        (self.slot, self.at, self.step)
    }
}

/// Where a frame reads a card's record while a script plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordAt {
    /// The record carried by step `index` in beat `beat` of the playing script.
    Step { beat: u16, index: u16 },
    /// The record in the view the script leads to (`Motion::view`).
    After,
}

/// A card and a stack ability can have the same number but change at different times.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TurnKey {
    Card(usize),
    Ability(u32),
}

/// From `at` on the script's clock, the card or ability shows `record` (keeping its previous
/// record when `record` is `None`) and rests at `place` (keeping its previous place when
/// `place` is `None`). Sorted by `(key, at, step)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn {
    pub key: TurnKey,
    pub at: u64,
    pub step: usize,
    pub record: Option<RecordAt>,
    pub place: Option<Place>,
}

impl Turn {
    pub fn order(&self) -> (TurnKey, u64, usize) {
        (self.key, self.at, self.step)
    }
}

/// A new pile count for a card when a step changes its placement.
#[derive(Clone, Copy, Debug)]
pub struct PileCount {
    pub slot: usize,
    pub at: u64,
    pub step: usize,
    pub copies: u64,
}

impl PileCount {
    pub fn order(&self) -> (usize, u64, usize) {
        (self.slot, self.at, self.step)
    }
}

impl<'a> Motion<'a> {
    /// The turns this script has applied to `key` by its time, in chronological order.
    fn turns_for(&self, key: TurnKey) -> &[Turn] {
        let first = self.turns.partition_point(|turn| turn.key < key);
        let end = self
            .turns
            .partition_point(|turn| (turn.key, turn.at) <= (key, self.t));
        &self.turns[first.min(end)..end]
    }

    /// The latest resting place this script has applied to `slot` by its time.
    pub(super) fn place_at(&self, slot: usize) -> Option<Place> {
        self.turns_for(TurnKey::Card(slot))
            .iter()
            .rev()
            .find_map(|turn| turn.place)
    }

    /// The `ObjectView` that `source` names for `slot`.
    pub(super) fn record_for(&self, slot: usize, source: RecordAt) -> Option<&'a ObjectView> {
        match source {
            RecordAt::Step { beat, index } => {
                let act = &self
                    .view
                    .script
                    .as_ref()?
                    .beats
                    .get(usize::from(beat))?
                    .get(usize::from(index))?
                    .act;
                if let Some(object) = act.object()
                    && usize::from(object.slot.0) == slot
                {
                    return Some(object);
                }
                if let Act::Set {
                    fact: Fact::ShuffledLibrary { cards, .. },
                } = act
                {
                    return cards
                        .iter()
                        .rev()
                        .find(|object| usize::from(object.slot.0) == slot);
                }
                None
            }
            RecordAt::After => {
                let last = self.finals.cards.get(slot)?.as_ref()?;
                self.view.objects.get(last.view_index as usize)
            }
        }
    }

    /// The `ObjectView` currently shown for `slot` at this script time, if a step has set one.
    #[must_use]
    pub fn record_at(&self, slot: usize) -> Option<&'a ObjectView> {
        self.turns_for(TurnKey::Card(slot))
            .iter()
            .rev()
            .find_map(|turn| turn.record.and_then(|record| self.record_for(slot, record)))
    }

    /// The last version of a spell or ability the script has shown by this time. Its
    /// announcement can change its text even when it resolves before the next view.
    pub(super) fn stepped_item(&self, key: TurnKey) -> Option<&'a StackItem> {
        self.turns_for(key).iter().rev().find_map(|turn| {
            let RecordAt::Step { beat, index } = turn.record? else {
                return None;
            };
            let act = &self
                .view
                .script
                .as_ref()?
                .beats
                .get(usize::from(beat))?
                .get(usize::from(index))?
                .act;
            act.stack_item()
        })
    }

    /// The last two zone changes this script has begun for the card in `slot` by its time, the
    /// latest last.
    pub(super) fn zone_changes(&self, slot: usize) -> (Option<ZoneChange>, Option<ZoneChange>) {
        let first = self.zones.partition_point(|change| change.slot < slot);
        let end = self
            .zones
            .partition_point(|change| (change.slot, change.at) <= (slot, self.t));
        let begun = &self.zones[first.min(end)..end];
        match begun {
            [] => (None, None),
            [last] => (None, Some(*last)),
            [.., before, last] => (Some(*before), Some(*last)),
        }
    }

    /// The last pile count this script applied to the card in `slot`.
    pub(super) fn copies(&self, slot: usize) -> Option<u64> {
        let end = self
            .pile_counts
            .partition_point(|change| (change.slot, change.at) <= (slot, self.t));
        self.pile_counts[..end]
            .last()
            .filter(|change| change.slot == slot)
            .map(|change| change.copies)
    }
}

impl super::Table {
    /// Whether the card in `slot`, drawn as `object` says, lies under a card that wears its
    /// badges for it. Copies in a pile share the badges of its top card. While a script plays,
    /// one of them can leave the others, as each of two attackers in one pile strikes in turn:
    /// neither the striker nor the copy that the top card leaves behind is covered then.
    pub(super) fn beneath_pile(
        &self,
        slot: usize,
        object: &SceneObject,
        motion: Motion<'_>,
    ) -> bool {
        if object.copies > 0 || !object.place.on_battlefield() {
            return true;
        }
        // A card that a step's act carries is painted over the cards that lie in their rows
        // (`PaintBand::Moving`), however low it flies: a striker coming back to its pile lies
        // over the top card until it lands.
        let flies = |slot: usize| {
            (motion.tracks.get(slot))
                .is_some_and(|track| track.crossing(motion.t) || track.paused(motion.t))
        };
        let flying = flies(slot);
        // The cards of a pile rest within `MOST_PILE_STEPS` of its top card. While they stay a
        // pile, they keep the same distance on the screen, to within one step.
        let step = self.layout.pile_step * object.pose.scale;
        let screen = |pose: Pose| self.camera.to_screen(pose.position);
        let drawn = screen(object.pose);
        let slack = Pose {
            position: object.pose.position + step.extend(0.0),
            ..object.pose
        };
        let slack = screen(slack).distance(drawn);
        [&self.objects, motion.finals].into_iter().any(|objects| {
            let Some(rest) = objects.cards.get(slot).copied().flatten() else {
                return false;
            };
            objects.cards.iter().enumerate().any(|(other, top)| {
                let Some(top) = top.as_ref().filter(|top| {
                    other != slot && top.visible && top.copies > 0 && top.place == object.place
                }) else {
                    return false;
                };
                let apart = top.pose.position.truncate() - rest.pose.position.truncate();
                if apart.length() > step.length() * (MOST_PILE_STEPS + 1.0) {
                    return false;
                }
                let pose = motion
                    .tracks
                    .get(other)
                    .filter(|track| !track.segments().is_empty())
                    .map_or(top.pose, |track| track.pose_at(motion.t));
                let over = flies(other);
                let shifted = (screen(pose) - drawn) - (screen(top.pose) - screen(rest.pose));
                (over || !flying)
                    && (over != flying || pose.position.z >= object.pose.position.z)
                    && shifted.length() <= slack
            })
        })
    }

    /// A card waiting between steps can still be drawn in an earlier zone while its record
    /// already names its destination. A press would act on the card before it arrives.
    pub(super) fn waiting_between_zones(&self, slot: usize, motion: Motion<'_>) -> bool {
        motion.tracks.get(slot).is_some_and(|track| {
            track.begun(motion.t)
                && !track.settled(motion.t)
                && !track.moving(motion.t)
                && self.objects.card_place(slot) != motion.finals.card_place(slot)
        })
    }

    /// An arriving creature's effect waits for the zone change's motion to finish. A tap or
    /// another motion on the battlefield keeps the effect attached to the creature.
    pub(super) fn landed(&self, slot: usize, motion: Option<Motion<'_>>) -> bool {
        let Some(motion) = motion else {
            return true;
        };
        let (_, arrival) = motion.zone_changes(slot);
        let Some(arrival) = arrival else {
            return self
                .objects
                .cards
                .get(slot)
                .copied()
                .flatten()
                .is_some_and(|rest| rest.place.on_battlefield());
        };
        arrival.zone == Some(ZoneName::Battlefield)
            && motion.tracks.get(slot).is_none_or(|track| {
                track.segments().iter().all(|segment| {
                    segment.end() <= motion.t
                        || segment.step.is_none_or(|step| step.number != arrival.step)
                        || !segment.shifts()
                })
            })
    }

    /// The table transitions contributing to one card's drawn pose at this moment.
    pub fn transitions_for_probe(&self, slot: usize, now: u64) -> Vec<&'static str> {
        let Some(mut object) = self.objects.cards.get(slot).copied().flatten() else {
            return Vec::new();
        };
        [
            (self.slide_look(slot, &mut object, now), "row scroll"),
            (self.tray_look(slot, &mut object, now), "tray transition"),
            (
                self.shown_look(slot, &mut object, now),
                "screen box transition",
            ),
        ]
        .into_iter()
        .filter_map(|(active, name)| active.then_some(name))
        .collect()
    }
}

/// Whether `item` is the spell whose card is in `slot`.
fn is_spell(item: &StackItem, slot: usize) -> bool {
    matches!(item, StackItem::Spell { slot: card, .. } if usize::from(card.0) == slot)
}

/// What the stack says about a spell that its card is drawn with.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct OnStack<'a> {
    /// The X announced, once it is.
    pub(super) x: Option<u64>,
    /// Its costs include a waterbend cost.
    pub(super) waterbends: bool,
    /// The first cost paid for the spell that has a stack badge.
    pub(super) cast_for: Option<&'a PaidCost>,
}

impl<'a> OnStack<'a> {
    /// The spell in `slot` as `motion` or else `view` has it at the moment drawn.
    pub(super) fn of(slot: usize, view: &'a PlayerView, motion: Option<Motion<'a>>) -> Self {
        let stepped = motion
            .as_ref()
            .and_then(|motion| motion.stepped_item(TurnKey::Card(slot)));
        let views = [motion.map(|motion| motion.view), Some(view)];
        let mut views = views.into_iter().flatten();
        let item = stepped.or_else(|| {
            (views.clone()).find_map(|view| {
                view.stack_with_resolving()
                    .find(|item| is_spell(item, slot))
            })
        });
        let Some(StackItem::Spell {
            x,
            taps_to_pay,
            paid,
            ..
        }) = item
        else {
            return OnStack::default();
        };
        let card = |view| stack_spell_x(view, ObjectId(u16::try_from(slot).ok()?));
        OnStack {
            x: stepped.map(|_| *x).or_else(|| views.find_map(card)),
            waterbends: *taps_to_pay == Some(true),
            cast_for: paid.iter().find(|cost| {
                matches!(
                    cost,
                    PaidCost::BeamMeUp
                        | PaidCost::WebSlinging
                        | PaidCost::Mayhem
                        | PaidCost::Gift
                        | PaidCost::Spectacle
                        | PaidCost::Kicker
                        | PaidCost::KickerWith { .. }
                        | PaidCost::StickerKicker
                        | PaidCost::SquadWith { .. }
                        | PaidCost::Assist { .. }
                )
            }),
        }
    }
}
