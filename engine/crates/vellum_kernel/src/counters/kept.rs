//! Counters that stay on an object as it changes zones, and what they do to a card that is not on
//! the battlefield.
//!
//! Implements: none. Moves the counters of the parent module, whose rules say when they end.

use vellum_card::{Keywords, Layer};

use super::{COUNTERS, NO_TIMESTAMP, Row};
use crate::event::Sink;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Queue};
use crate::state::{State, Zone};
use crate::table::GameTable;
use crate::zone::Place;

/// More timestamps than one zone move takes.
const TAKEN_BY_A_MOVE: u16 = 64;

impl<L: Layout> State<L> {
    /// [`State::move_object`] of an object whose counters stay on it, which the rules say
    /// (`vellum_card`'s `Ability::retain_counters_except`): the exception to CR 122.2. The counters
    /// are the same ones, so there is no event of putting them, and a keyword counter keeps the
    /// timestamp it had (see [CR 613.7c]): "Each counter receives a timestamp as it’s put on an
    /// object or player."
    ///
    /// [CR 613.7c]: https://yawgatog.com/resources/magic-rules/#R6137c
    #[cold]
    #[inline(never)]
    pub fn move_object_with_counters(
        &mut self,
        sink: &mut Sink<L>,
        slot: L::Slot,
        to: Zone,
        place: Place,
    ) -> Result<(), Full> {
        // The counters are off the state while the object moves, so their timestamps must not be
        // numbered again then.
        self.leave_timestamps(TAKEN_BY_A_MOVE);
        let fields = self.object(slot).counters;
        let mut rows = <L::Queue<Row<L>, COUNTERS>>::default();
        for &row in self.counter_rows(slot).iter() {
            rows.push(row)?;
        }
        self.move_object(sink, slot, to, place)?;
        self.object_mut(slot).counters = fields;
        for &row in rows.iter() {
            self.counters.rows.push(row)?;
            self.keyed.insert(slot);
        }
        // The static abilities that read counters read them on this object in its new zone.
        self.flags.derived_dirty = true;
        Ok(())
    }

    /// The power and toughness of the card in `slot`, which is not on the battlefield, with what
    /// the counters on it add (see [CR 122.1a]): "A +X/+Y counter on a creature or on a creature
    /// card in a zone other than the battlefield, where X and Y are numbers, adds X to that
    /// object's power and Y to that object's toughness."
    ///
    /// [CR 122.1a]: https://yawgatog.com/resources/magic-rules/#R1221a
    #[cold]
    #[inline(never)]
    pub(crate) fn with_counters_elsewhere(
        &self,
        slot: L::Slot,
        (power, toughness): (L::Pt, L::Pt),
        record: &mut dyn FnMut(Layer, L::Pt, L::Pt),
    ) -> (L::Pt, L::Pt) {
        let (mut up, mut out) = (0i64, 0i64);
        for (kind, n) in self.counters(slot).iter() {
            if let Some((p, t)) = kind.pt_change() {
                up += i64::from(p) * n.to_i64();
                out += i64::from(t) * n.to_i64();
            }
        }
        if (up, out) == (0, 0) {
            return (power, toughness);
        }
        let changed = (
            L::Pt::saturating_from_i64(power.to_i64() + up),
            L::Pt::saturating_from_i64(toughness.to_i64() + out),
        );
        record(Layer::PtModifying, changed.0, changed.1);
        changed
    }

    /// The keywords that counters give the card in `slot`, which is not on the battlefield (see
    /// [CR 122.1b]): "A keyword counter on a permanent or on a card in a zone other than the
    /// battlefield causes that object to gain that keyword." A card in a graveyard that an effect
    /// takes all abilities from has only those of the counters put on it since the effect began
    /// (see CR 613.7).
    ///
    /// [CR 122.1b]: https://yawgatog.com/resources/magic-rules/#R1221b
    #[cold]
    #[inline(never)]
    pub(crate) fn counter_keywords_elsewhere(&self, t: &GameTable, slot: L::Slot) -> Keywords {
        let lost = self.last_graveyard_ability_loss(t, slot);
        self.counter_rows(slot)
            .iter()
            .filter(|row| row.timestamp != NO_TIMESTAMP)
            .filter(|row| lost.is_none_or(|(_, since)| row.timestamp > since))
            .fold(Keywords::NONE, |all, row| all.union(row.kind.keywords()))
    }
}
