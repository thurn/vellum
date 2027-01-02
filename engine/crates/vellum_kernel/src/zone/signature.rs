//! Structural equality of objects for interchangeable candidates and token stacks.
//!
//! Implements: none. Compares engine object state rather than a Comprehensive Rule.

use crate::layout::Layout;
use crate::stacks::TokenMultiplicity;
use crate::state::{AbilityMask, Derived, Object, State, Tracked};
use crate::store::Stored;

/// What [`State::signature`] compares two objects by: the object, for a permanent its layer
/// results and what is tracked of it, and what the stores hold about it: its memos, the
/// counters it keeps in no field and the continuous effects on it.
pub type Signature<'a, L> = (Object<L>, Option<(Derived<L>, Tracked)>, Stored<'a, L>);

impl<L: Layout> State<L> {
    /// What makes two objects interchangeable (§7.2): every field but the incarnation, the
    /// timestamp and the battlefield index, for a permanent its characteristics after
    /// continuous effects and what is tracked of it this turn, what it remembers of how
    /// it was cast, and the continuous effects on it, so two untapped basic lands match but
    /// a stolen Mana Crypt does not match your own, nor a creature that got -2/-0 one that
    /// didn't, nor a kicked creature one that was not, nor a planeswalker whose loyalty
    /// ability was activated one whose was not, nor a permanent with a counter one without
    /// it, nor a creature that is bigger until end of turn one that is as big for good, nor
    /// a card a player may cast from where it is one they may not. With nothing stored
    /// about the object, its memos, the counters it keeps in no field and its effects cost
    /// one bit test ([`Stored`]). A phased-out permanent has none of a permanent's parts
    /// ([`Object::on_battlefield`]); its phased-out flag tells it from one phased in.
    pub fn signature(&self, slot: L::Slot) -> Signature<'_, L> {
        let o = self.object(slot);
        let permanent = o
            .on_battlefield()
            .then(|| (*self.derived(slot), self.trackers(slot)));
        (
            Object {
                incarnation: 0,
                timestamp: 0,
                battlefield_index: L::Index::default(),
                multiplicity: L::Multiplicity::ONE,
                ..o.clone()
            },
            permanent,
            self.stored(slot),
        )
    }

    /// Whether the objects in two slots have one [`State::signature`], read where they are:
    /// building two signatures copies both objects and their derived characteristics, and
    /// every list of candidates compares its pairs.
    pub fn same_signature(&self, a: L::Slot, b: L::Slot) -> bool {
        // Every field is named, so a new one has to be compared or left out here too.
        let Object {
            card,
            incarnation: _,
            zone,
            owner,
            base_controller,
            flags,
            damage,
            counters,
            attached_to,
            timestamp: _,
            face,
            combat,
            battlefield_index: _,
            multiplicity: _,
        } = self.object(a);
        let other = self.object(b);
        let permanent = self.object(a).on_battlefield();
        let same_permanent = || {
            let (da, db) = (self.derived(a), self.derived(b));
            let (ga, gb) = (da.granted, db.granted);
            let same_derived = if ga == gb {
                da == db
            } else {
                let (mut ca, mut cb) = (*da, *db);
                ca.granted = Default::default();
                cb.granted = Default::default();
                ca == cb && self.same_granted(ga, gb)
            };
            same_derived && self.trackers(a) == self.trackers(b)
        };
        let same = *card == other.card
            && *zone == other.zone
            && *flags == other.flags
            && *owner == other.owner
            && *base_controller == other.base_controller
            && *face == other.face
            && *damage == other.damage
            && *attached_to == other.attached_to
            && *combat == other.combat
            && *counters == other.counters
            && permanent == other.on_battlefield()
            && (!permanent || same_permanent())
            && self.stored(a) == self.stored(b);
        debug_assert_eq!(same, {
            let (mut sa, mut sb) = (self.signature(a), self.signature(b));
            let grants_match = match (&mut sa.1, &mut sb.1) {
                (Some((da, _)), Some((db, _))) => {
                    let ok = self.same_granted(da.granted, db.granted);
                    da.granted = Default::default();
                    db.granted = Default::default();
                    ok
                }
                _ => true,
            };
            grants_match && sa == sb
        });
        same
    }

    /// Whether two `granted` masks grant the same multiset of `(card, grant)` abilities,
    /// ignoring which row index each token holds.
    fn same_granted(&self, mut a: L::AbilityMask, mut b: L::AbilityMask) -> bool {
        if a == b {
            return true;
        }
        let rows = self.grant_rows();
        while !a.is_empty() {
            let ka = a.lowest();
            a = a.without_lowest();
            let ra = rows[ka];
            let mut scan = b;
            let mut matched = false;
            while !scan.is_empty() {
                let kb = scan.lowest();
                scan = scan.without_lowest();
                let rb = rows[kb];
                if (rb.card, rb.grant) == (ra.card, ra.grant) {
                    b = b.without_row(kb);
                    matched = true;
                    break;
                }
            }
            if !matched {
                return false;
            }
        }
        b.is_empty()
    }
}
