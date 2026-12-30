//! Finding a loop of mandatory actions ([CR 104.4b]): "If a game that's not using the
//! limited range of influence option (including a two-player game) somehow enters a "loop" of
//! mandatory actions, repeating a sequence of events with no way to stop, the game is a draw.
//! Loops that contain an optional action don't result in a draw."
//!
//! The state counts the resolutions in a row in which no player made a choice ([`Repeats`]):
//! a choice is an answer picked from more than one candidate, other than passing priority. Once
//! more than [`Repeats::QUIET`] resolutions have passed so, each one that ends compares a
//! [canonical hash](State::canonical_hash) of the state with a stored one, and stores its own
//! each time the count reaches a power of two (Brent's method): so one stored hash finds a loop
//! of any length, within about twice its length of resolutions. A resolution that left other
//! life totals or zone sizes than the stored position had is no repeat, and takes no hash
//! ([`State::repeat_marks`]). A match is a position that
//! repeats with no choice between, which can only repeat again, and the game is a draw.
//!
//! A loop with an optional action in it, as a "may" a player answers, resets the count at each
//! answer, so it is never a draw here and runs to its budget.
//!
//! [CR 104.4b]: https://yawgatog.com/resources/magic-rules/#R1044b
//!
//! Implements: CR 104.4b

use std::cell::{Cell, RefCell};
use std::hash::{Hash, Hasher};

use crate::ids::SlotId;
use crate::layout::{Large, Layout, Number as _, PerLayout, Queue};
use crate::state::{State, Zone};

/// The resolutions in a row with no choice, and the hash a loop is compared with: part of the
/// state, so a game stays a pure function of its choices, and left out of its `Hash`, as
/// bookkeeping about the past that only this check reads: two states equal in all else play
/// the same game but for when a repeat is found, and no pinned hash changed with the field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Repeats {
    /// Resolutions since the last choice, saturating.
    quiet: u16,
    /// The [`State::repeat_marks`] of the position `stored` was taken of.
    marks: u32,
    /// The canonical hash stored at the last power of two of `quiet` past [`Repeats::QUIET`].
    stored: u64,
}

impl Repeats {
    /// The resolutions with no choice before any hash is taken: ordinary play, in which a
    /// player chooses something every few resolutions, pays one increment and one compare.
    pub const QUIET: u16 = 8;
}

/// Consecutive answered decisions that leave the game's hash unchanged before a fuzzer fails
/// the game as stuck.
pub const SAME_STATE_LIMIT: usize = 200;

/// Counts consecutive decisions whose hash matches the previous decision's hash, failing once
/// [`SAME_STATE_LIMIT`] consecutive decisions leave it unchanged.
#[derive(Clone, Copy, Debug, Default)]
pub struct SameState {
    last: Option<u64>,
    unchanged: usize,
}

impl SameState {
    /// Records `hash` at the current decision, returning `Err(count)` when [`SAME_STATE_LIMIT`]
    /// consecutive decisions have left the hash unchanged.
    pub fn observe(&mut self, hash: u64) -> Result<(), usize> {
        if self.last == Some(hash) {
            self.unchanged += 1;
            if self.unchanged >= SAME_STATE_LIMIT {
                return Err(self.unchanged);
            }
        } else {
            self.last = Some(hash);
            self.unchanged = 0;
        }
        Ok(())
    }
}

/// The hasher of [`State::canonical_hash`]. It mixes in each integer written with one 64-bit
/// multiplication whose two halves are folded together, because a state feeds its hash as
/// hundreds of thousands of small integers and the standard library's `SipHash` spends about 60
/// instructions on each. `SipHash`'s protection against chosen inputs has no use here.
///
/// The hash is part of the game ([`Repeats`]), so it is the same on every platform: nothing
/// seeds it, an integer of any width is mixed as the `u64` of its value, and bytes are read
/// as little-endian.
struct WordHasher(u64);

impl WordHasher {
    /// An odd number with no pattern in its bits: the fraction of the golden ratio.
    const MULTIPLIER: u64 = 0x9e37_79b9_7f4a_7c15;

    fn new() -> WordHasher {
        // The first bits of the fraction of pi. Any start but 0 will do, which would leave
        // leading zeros unmixed.
        WordHasher(0x243f_6a88_85a3_08d3)
    }

    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the high half is folded in beside the low one"
    )]
    fn mix(&mut self, word: u64) {
        let product = u128::from(self.0 ^ word) * u128::from(Self::MULTIPLIER);
        self.0 = (product as u64) ^ ((product >> 64) as u64);
    }
}

/// The signed `write_*` methods default to the unsigned ones.
impl Hasher for WordHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    /// Mixes eight bytes at a time, and then the rest with how many they are, so that trailing
    /// zeros count. A slice of integers arrives here whole.
    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "fewer than eight bytes are left over"
    )]
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for &word in words {
            self.mix(u64::from_le_bytes(word));
        }
        if !rest.is_empty() {
            let mut last = [0; 8];
            last[..rest.len()].copy_from_slice(rest);
            last[7] = rest.len() as u8;
            self.mix(u64::from_le_bytes(last));
        }
    }

    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.mix(u64::from(i));
    }

    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.mix(u64::from(i));
    }

    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.mix(u64::from(i));
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.mix(i);
    }

    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the high half is mixed after the low one"
    )]
    fn write_u128(&mut self, i: u128) {
        self.mix(i as u64);
        self.mix((i >> 64) as u64);
    }

    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.mix(i as u64);
    }
}

struct CanonicalHash;

impl PerLayout for CanonicalHash {
    type Of<L: Layout> = fn(&State<L>) -> u64;
}

impl<L: Layout> State<L> {
    /// A player chose something other than passing priority, among more than one candidate:
    /// no loop that runs through this moment is mandatory.
    #[inline]
    pub fn note_choice(&mut self) {
        self.repeats.quiet = 0;
    }

    /// A spell or ability finished resolving. Says whether the state is one it was at an
    /// earlier resolution since the last choice: a loop of mandatory actions, which the caller
    /// ends as a draw.
    #[inline]
    pub fn note_resolution(&mut self) -> bool {
        // Repeat detection only checks `> Repeats::QUIET`, so saturating at `u8::MAX` is exact.
        self.repeats.quiet = self.repeats.quiet.saturating_add(1);
        self.repeats.quiet > Repeats::QUIET && self.compare_repeat()
    }

    #[cold]
    #[inline(never)]
    fn compare_repeat(&mut self) -> bool {
        let quiet = self.repeats.quiet;
        let marks = self.repeat_marks();
        // The first hash taken is stored, and only compared from the next resolution on.
        let may_repeat = quiet > Repeats::QUIET + 1 && marks == self.repeats.marks;
        let stores = quiet == Repeats::QUIET + 1 || quiet.is_power_of_two();
        if !may_repeat && !stores {
            return false;
        }
        let hash = self.canonical_hash();
        if may_repeat && hash == self.repeats.stored {
            return true;
        }
        if stores {
            self.repeats.marks = marks;
            self.repeats.stored = hash;
        }
        false
    }

    /// A few numbers of the position, hashed: each player's life and how many objects they own in
    /// each zone, and the random streams. [`State::canonical_hash`] covers all of them, so two
    /// positions with different marks have different canonical hashes, and a position whose marks
    /// are not the stored ones is no repeat. The canonical hash reads the whole game in Large,
    /// thousands of times the work of these. They are the same in both layouts, as that hash is.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the last word mixed in is folded to 32 bits"
    )]
    fn repeat_marks(&self) -> u32 {
        let mut h = WordHasher::new();
        for p in self.seated().in_seat_order() {
            self.player(p).life().to_i64().hash(&mut h);
            for zone in self.zones.members[p.index()] {
                zone.count().hash(&mut h);
            }
        }
        self.rng.hash(&mut h);
        h.finish() as u32
    }

    /// A hash of the game that is the same for two positions that differ only in names the
    /// game gives as it goes: every field `Hash` feeds but the budgets, with each object's
    /// incarnation left out and each reference to one read as how many zone changes ago it was
    /// current (up to [`STALEST`]), and each timestamp read as its rank among the live ones
    /// (an object off the battlefield keeps a stale one, read as none). A loop that returns its cards to where
    /// they were changes their incarnations and timestamps each time around, and nothing else.
    ///
    /// The random streams are hashed, so a loop that shuffles is not a repeat. Both layouts
    /// hash the position in Large so a game can still use its stored checkpoint after widening.
    pub fn canonical_hash(&self) -> u64 {
        L::of::<CanonicalHash>(
            |state| state.widen().hash_for_repeats(),
            State::<Large>::hash_with_suspended_games,
        )(self)
    }
}

impl State<Large> {
    fn hash_for_repeats(&self) -> u64 {
        let incarnations = <Large as Layout>::Slot::all()
            .map(|slot| self.objects[slot.index()].incarnation)
            .collect();
        let emblems = self.emblem_slots();
        let buried = self.timestamped_in_graveyards() | self.timestamped_on_stack();
        let encoded = self.encoded_cards();
        let mut live: Vec<u16> = self
            .battlefield
            .iter()
            .map(|&slot| self.objects[slot.index()].timestamp)
            .chain(self.effects().iter().map(|e| e.timestamp))
            .chain(
                emblems
                    .iter()
                    .map(|slot| self.objects[slot.index()].timestamp),
            )
            .chain(
                buried
                    .iter()
                    .map(|slot| self.objects[slot.index()].timestamp),
            )
            .chain(
                encoded
                    .iter()
                    .map(|slot| self.objects[slot.index()].timestamp),
            )
            .collect();
        crate::sorting::sort(&mut live);
        live.dedup();
        let _canonical = Canonical::begin(Names { incarnations, live });
        let mut h = WordHasher::new();
        self.hash_position(&mut h, false);
        // An emblem's own hash feeds no timestamp, as a commander's beside it in the command zone
        // is stale, and neither does a card's in a graveyard or exile, whose timestamp counts
        // only in a game with static abilities that work there or encoded cipher cards. Any other
        // game feeds nothing here.
        for slot in emblems.iter().chain(buried.iter()).chain(encoded.iter()) {
            timestamp(self.objects[slot.index()].timestamp, true).hash(&mut h);
        }
        h.finish()
    }

    fn hash_with_suspended_games(&self) -> u64 {
        let current = self.hash_for_repeats();
        let Some(outer) = self.suspended_game() else {
            return current;
        };
        // The suspended game numbers object incarnations and timestamps in its own state.
        let mut h = WordHasher::new();
        (current, outer.hash_with_suspended_games()).hash(&mut h);
        h.finish()
    }
}

/// The names [`State::canonical_hash`] reads canonically: each slot's current incarnation and
/// the live timestamps in order.
struct Names {
    incarnations: Vec<u16>,
    live: Vec<u16>,
}

thread_local! {
    /// Whether a canonical hash is under way on this thread: the one read an ordinary hash
    /// pays.
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static NAMES: RefCell<Option<Names>> = const { RefCell::new(None) };
}

/// A canonical hash under way, ended as it drops, even by a panic.
struct Canonical;

impl Canonical {
    fn begin(names: Names) -> Canonical {
        NAMES.set(Some(names));
        ACTIVE.set(true);
        Canonical
    }
}

impl Drop for Canonical {
    fn drop(&mut self) {
        ACTIVE.set(false);
        NAMES.set(None);
    }
}

/// The most zone changes ago a canonical hash tells a reference's object was current. A
/// reference staler than this reads as this, however stale it is.
///
/// A loop can leave behind a reference to an object of its own: a triggered ability waiting
/// on the stack under the loop names the object that triggered it, and the loop moves that
/// card on each time around. Counted exactly, the reference grows one loop staler each time,
/// so no position would ever repeat and the loop would run until the card's incarnation ran
/// out. A stale reference names no object in the game. All it still says is which row of
/// last-known information it reads, and that row is keyed by a reference read the same way.
/// Reading the stalest alike could hide only whether such a reference and such a row match
/// when both are more than this many zone changes stale, and going round a loop does not
/// change that.
const STALEST: u16 = 255;

/// What a `Hash` feeds for a reference to incarnation `incarnation` of the object in the slot
/// at `slot`: the incarnation itself, or in a canonical hash how many zone changes ago it was
/// current, at most [`STALEST`].
#[inline]
pub(crate) fn reference(slot: usize, incarnation: u16) -> u16 {
    if !ACTIVE.get() {
        return incarnation;
    }
    NAMES.with_borrow(|n| {
        n.as_ref().map_or(incarnation, |n| {
            let ago = n.incarnations[slot].wrapping_sub(incarnation);
            // A reference ahead of the object's incarnation, which wraps to past half the
            // range, keeps its distance.
            if (STALEST..=u16::MAX / 2).contains(&ago) {
                STALEST
            } else {
                ago
            }
        })
    })
}

/// What a `Hash` feeds for an object's own incarnation: none in a canonical hash.
#[inline]
pub(crate) fn incarnation(incarnation: u16) -> u16 {
    if ACTIVE.get() { 0 } else { incarnation }
}

/// What a `Hash` feeds for a timestamp, `live` if the layers compare it: in a canonical hash
/// its rank among the live ones, and none for a stale one.
#[inline]
pub(crate) fn timestamp(timestamp: u16, live: bool) -> u16 {
    if !ACTIVE.get() {
        return timestamp;
    }
    NAMES.with_borrow(|n| match n {
        Some(n) if live => {
            u16::try_from(n.live.partition_point(|&t| t < timestamp)).unwrap_or(u16::MAX)
        }
        _ => 0,
    })
}

/// What a `Hash` feeds for the next timestamp to give: in a canonical hash, how many are live.
#[inline]
pub(crate) fn next_timestamp(next: u16) -> u16 {
    if !ACTIVE.get() {
        return next;
    }
    NAMES.with_borrow(|n| {
        n.as_ref()
            .map_or(next, |n| u16::try_from(n.live.len()).unwrap_or(u16::MAX))
    })
}

/// Whether an object in `zone` has a live timestamp.
#[inline]
pub(crate) fn timestamp_live(zone: Zone) -> bool {
    zone == Zone::Battlefield
}

#[cfg(test)]
mod tests {
    use std::hash::{DefaultHasher, Hash, Hasher};

    use crate::ids::{CardId, Seat, SlotId};
    use crate::layout::Small;
    use crate::profile::Profile;
    use crate::reference::Permanent;
    use crate::repeats::Repeats;
    use crate::state::{Continuous, Duration, LayerChange, State};
    use crate::{CardIx, Slot};

    fn hash(s: &State<Small>) -> u64 {
        let mut h = DefaultHasher::new();
        s.hash(&mut h);
        h.finish()
    }

    /// A state with a continuous effect on the object in slot 0, after that object changed
    /// zones `moved` times and `given` timestamps were given, as a loop that moves the object
    /// around and back leaves them.
    fn referring(moved: u16, given: u16) -> State<Small> {
        let mut s: State<Small> = State::empty(Profile::EXACT);
        s.objects[0].incarnation += moved;
        s.zones.next_timestamp += given;
        let on = s.object_ref(Slot::from_index(0));
        let effect = Continuous::Layer(Permanent::unchecked(on), LayerChange::ModifyPt(1, 1));
        s.start_effect(CardIx::from_index(0), effect, Duration::Indefinite)
            .unwrap();
        s
    }

    /// Two positions that differ only in incarnations and timestamps have one canonical hash,
    /// though their hashes differ; a stale reference is not a current one.
    #[test]
    fn the_canonical_hash_ignores_names_the_game_gives() {
        let s = referring(0, 0);
        let r = referring(3, 7);
        assert_ne!(hash(&s), hash(&r));
        assert_eq!(s.canonical_hash(), r.canonical_hash());
        let mut stale = r;
        stale.objects[0].incarnation += 1;
        assert_ne!(s.canonical_hash(), stale.canonical_hash());
    }

    /// A reference more than `STALEST` zone changes stale reads the same however stale it is,
    /// so a loop that moves on the card a waiting trigger names still repeats. One a few zone
    /// changes stale is still told apart from one a few more.
    #[test]
    fn the_canonical_hash_reads_the_stalest_references_alike() {
        let stale_by = |n: u16| {
            let mut s = referring(0, 0);
            s.objects[0].incarnation += n;
            s.canonical_hash()
        };
        assert_ne!(stale_by(1), stale_by(2));
        assert_eq!(stale_by(super::STALEST), stale_by(super::STALEST + 2));
        assert_eq!(stale_by(super::STALEST), stale_by(1000));
        assert_ne!(stale_by(super::STALEST - 1), stale_by(super::STALEST));
    }

    #[test]
    fn widening_preserves_a_mandatory_loop_checkpoint() {
        let mut small = referring(0, 0);
        for _ in 0..=Repeats::QUIET {
            assert!(!small.note_resolution());
        }

        let mut large = small.widen();
        assert_eq!(small.repeat_marks(), large.repeat_marks());
        assert!(small.note_resolution());
        assert!(large.note_resolution());
    }

    /// A position that repeats is a loop once more than `QUIET` resolutions passed with no
    /// choice; a choice in between starts the count again.
    #[test]
    fn a_repeat_with_no_choice_between_is_found() {
        let mut s = referring(0, 0);
        for _ in 0..=Repeats::QUIET {
            assert!(!s.note_resolution());
        }
        let mut other = referring(3, 7);
        other.repeats = s.repeats;
        assert!(other.note_resolution(), "the same position, renamed");
        s.note_choice();
        for _ in 0..=Repeats::QUIET {
            assert!(!s.note_resolution());
        }
        let mut changed = s;
        changed.players[Seat::new(1).index()].life -= 1;
        assert!(!changed.note_resolution(), "a different position");
        let mut damaged = s;
        damaged.objects[0].damage += 1;
        assert_eq!(damaged.repeat_marks(), s.repeat_marks());
        assert!(
            !damaged.note_resolution(),
            "a different position with the same life and zones"
        );
    }
}
