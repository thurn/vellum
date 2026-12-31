//! Timestamps ([CR 613.7]): "Within a layer or sublayer, determining which order effects are
//! applied in is usually done using a timestamp system. An effect with an earlier timestamp is
//! applied before an effect with a later timestamp." A permanent takes one as it enters, turns
//! face up or becomes attached, an emblem as a player gets it, and a resolved continuous effect as
//! it begins. The layers
//! also order keyword counters by timestamp ([CR 613.7c]): "Each counter receives a timestamp
//! as it’s put on an object or player."
//!
//! [CR 613.7c]: https://yawgatog.com/resources/magic-rules/#R6137c
//!
//! Implements: CR 613.7
//!
//! [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137

use crate::layout::{Layout, Queue};
use crate::state::State;

impl<L: Layout> State<L> {
    /// The next timestamp, later than every one given before. Only the order of timestamps
    /// means anything, so when the `u16` counter would run out, every live one is numbered
    /// again by its rank first ([`State::renumber_timestamps`]).
    #[inline]
    pub(crate) fn take_timestamp(&mut self) -> u16 {
        if self.zones.next_timestamp == u16::MAX {
            self.renumber_timestamps();
        }
        let timestamp = self.zones.next_timestamp;
        self.zones.next_timestamp = timestamp + 1;
        timestamp
    }

    /// Makes sure that the next `n` timestamps are given without numbering the live ones again
    /// ([`State::take_timestamp`]).
    pub(crate) fn leave_timestamps(&mut self, n: u16) {
        if self.zones.next_timestamp >= u16::MAX - n {
            self.renumber_timestamps();
        }
    }

    /// Gives the permanents of `order`, which took their timestamps together, those same
    /// timestamps again in the order listed: the earliest to the first. So the rules order
    /// permanents that entered the battlefield together ([CR 613.7m]): "If two or more objects
    /// would receive a timestamp simultaneously, such as by entering a zone simultaneously or
    /// becoming attached simultaneously, their relative timestamps are determined in APNAP
    /// order (see rule 101.4)."
    ///
    /// [CR 613.7m]: https://yawgatog.com/resources/magic-rules/#R6137m
    pub fn order_timestamps(&mut self, order: &[L::Slot]) {
        debug_assert!(order.len() <= 128, "a batch moves at most 128 objects");
        self.flags.derived_dirty = true;
        if self.order_with_stickers(order) {
            return;
        }
        let mut timestamps = [0u16; 128];
        let timestamps = &mut timestamps[..order.len()];
        for (timestamp, &slot) in timestamps.iter_mut().zip(order) {
            debug_assert_eq!(self.object(slot).zone, crate::state::Zone::Battlefield);
            *timestamp = self.object(slot).timestamp;
        }
        crate::sorting::sort(timestamps);
        for (&timestamp, &slot) in timestamps.iter().zip(order) {
            self.object_mut(slot).timestamp = timestamp;
        }
    }

    /// Numbers the live timestamps 0, 1, 2 and on in the order they were given: those of
    /// the permanents, emblems, continuous effects and keyword counters the layers compare, of the
    /// cards in graveyards and the spells on the stack in a game whose cards have static abilities
    /// that work there, and
    /// those by which a source holds its effects. Any other object off the battlefield keeps its
    /// stale timestamp, which nothing reads, and takes a new one as it enters. Out of line: a game comes here after some 65,000 timestamps, if ever.
    #[cold]
    #[inline(never)]
    fn renumber_timestamps(&mut self) {
        let emblems = self.emblem_slots();
        let objects: Vec<L::Slot> = (self.battlefield.iter().copied())
            .chain(emblems.iter())
            .chain(self.timestamped_in_graveyards().iter())
            .chain(self.timestamped_on_stack().iter())
            .chain(self.encoded_cards().iter())
            .collect();
        let mut live: Vec<u16> = (objects.iter())
            .map(|&slot| self.object(slot).timestamp)
            .collect();
        live.extend(self.effects.timestamps_mut().map(|t| *t));
        live.extend(self.counters.timestamps_mut().map(|t| *t));
        // A source holds its effects by their timestamps, which are numbered with them.
        live.extend(self.memos.held_timestamps_mut().map(|t| t.get()));
        crate::sorting::sort(&mut live);
        live.dedup();
        let rank = |timestamp: u16| {
            u16::try_from(live.partition_point(|&t| t < timestamp))
                .expect("fewer live timestamps than a u16 numbers")
        };
        for &slot in &objects {
            let o = self.object_mut(slot);
            o.timestamp = rank(o.timestamp);
        }
        for timestamp in self.effects.timestamps_mut() {
            *timestamp = rank(*timestamp);
        }
        for timestamp in self.counters.timestamps_mut() {
            *timestamp = rank(*timestamp);
        }
        for mut timestamp in self.memos.held_timestamps_mut() {
            timestamp.set(rank(timestamp.get()));
        }
        self.zones.next_timestamp =
            u16::try_from(live.len()).expect("fewer live timestamps than a u16 numbers");
    }
}

#[cfg(test)]
mod tests {
    use crate::ids::{CardId, SlotId};
    use crate::layout::Small;
    use crate::profile::Profile;
    use crate::reference::Permanent;
    use crate::state::{Continuous, Duration, LayerChange, State};
    use crate::{CardIx, Slot};

    /// When the counter would run out, the live timestamps are numbered again from 0 in
    /// their order, and the next one given is later than all of them.
    #[test]
    fn timestamps_are_numbered_again_by_rank_before_the_counter_runs_out() {
        let mut s: State<Small> = State::empty(Profile::EXACT);
        s.zones.next_timestamp = u16::MAX - 2;
        for i in 0..4 {
            let on = s.object_ref(Slot::from_index(i));
            let effect = Continuous::Layer(Permanent::unchecked(on), LayerChange::ModifyPt(1, 1));
            s.start_effect(CardIx::from_index(i), effect, Duration::Indefinite)
                .unwrap();
        }
        let timestamps: Vec<u16> = s.effects().iter().map(|e| e.timestamp).collect();
        assert_eq!(timestamps, [0, 1, 2, 3]);
        assert_eq!(s.zones.next_timestamp, 4);
    }

    /// A source holds its effects by their timestamps, which are numbered again with them, so
    /// it still holds each, and its effects still end as it leaves.
    #[test]
    fn a_source_holds_its_effects_after_the_timestamps_are_numbered_again() {
        let mut s: State<Small> = State::empty(Profile::EXACT);
        s.zones.next_timestamp = u16::MAX - 2;
        let source = Slot::from_index(10);
        s.object_mut(source).zone = crate::state::Zone::Battlefield;
        let source = Permanent::unchecked(s.object_ref(source));
        for i in 0..4 {
            let on = s.object_ref(Slot::from_index(i));
            let effect = Continuous::Layer(Permanent::unchecked(on), LayerChange::ModifyPt(1, 1));
            s.start_bound(source, CardIx::FIRST, effect, Duration::WhileSourceHere)
                .unwrap();
        }
        let timestamps: Vec<u16> = s.effects().iter().map(|e| e.timestamp).collect();
        assert_eq!(timestamps, [0, 1, 2, 3]);
        let held: Vec<u16> = s.memos.held().map(|(_, timestamp)| timestamp).collect();
        assert_eq!(
            held, timestamps,
            "each memo names its effect's new timestamp"
        );
        s.forget_stored(source.slot());
        assert!(s.effects().is_empty(), "they end with their source");
    }

    /// An emblem's timestamp orders its effects among the others', so it is numbered again with
    /// them and keeps its place between an earlier and a later one.
    #[test]
    fn an_emblem_keeps_its_place_as_the_timestamps_are_numbered_again() {
        let mut s: State<Small> = State::empty(Profile::EXACT);
        s.zones.next_timestamp = u16::MAX - 2;
        // The emblem takes the first free slot, so the effects are on others.
        let start = |s: &mut State<Small>, slot: usize| {
            let on = Permanent::unchecked(s.object_ref(Slot::from_index(slot)));
            let effect = Continuous::Layer(on, LayerChange::ModifyPt(1, 1));
            s.start_effect(CardIx::FIRST, effect, Duration::Indefinite)
                .unwrap();
        };
        start(&mut s, 20);
        s.add_emblem(crate::ids::Seat::P0, CardIx::FIRST).unwrap();
        start(&mut s, 21);
        let emblem = s.emblem_object(crate::ids::Seat::P0, 0).unwrap();
        let effects: Vec<u16> = s.effects().iter().map(|e| e.timestamp).collect();
        assert_eq!(effects, [0, 2]);
        assert_eq!(s.object(emblem.slot).timestamp(), 1);
    }

    /// Past the memos a small game holds, holding one more effect is `Full`, so the game
    /// continues in the large layout.
    #[test]
    fn holding_more_effects_than_the_small_memos_fit_is_full() {
        let mut s: State<Small> = State::empty(Profile::EXACT);
        let source = Slot::from_index(10);
        s.object_mut(source).zone = crate::state::Zone::Battlefield;
        let source = Permanent::unchecked(s.object_ref(source));
        let on = Permanent::unchecked(s.object_ref(Slot::from_index(1)));
        let full = (0..=crate::memos::MEMOS).find_map(|_| {
            let effect = Continuous::Layer(on, LayerChange::ModifyPt(1, 1));
            s.start_bound(source, CardIx::FIRST, effect, Duration::WhileSourceHere)
                .err()
        });
        assert!(full.is_some());
    }
}
