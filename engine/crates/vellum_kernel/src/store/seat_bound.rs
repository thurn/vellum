//! [`SeatBound`]: a kernel duration that names a player, as its kind and the player's seat in
//! one byte.
//!
//! Implements: none. Encodes which player a stored duration names.

use crate::ids::Seat;

/// What a duration that names a player waits for. "You" in each is the player its
/// [`SeatBound`] names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SeatBoundKind {
    /// "Until your next turn": it ends as that player's next turn begins.
    NextTurn,
    /// "Until your next end step": it ends as that player's next end step begins.
    NextEndStep,
    /// "For as long as you control [the source]": it ends once that player no longer
    /// controls the effect's source (`State::end_unbound`).
    YouControlSource,
    /// "For as long as you control [the source] and it remains tapped": it ends once that
    /// player no longer controls the source or the source untaps (`State::end_unbound`).
    YouControlSourceTapped,
    /// "Until the end of your next turn", before that turn has begun: as that player's next
    /// turn begins it becomes "until end of turn" (`State::shorten`), and so ends in that
    /// turn's cleanup step.
    EndOfNextTurn,
    /// "During that player's next turn", before that turn has begun: the effect changes nothing
    /// yet. As that player's next turn begins it becomes "until end of turn"
    /// (`State::begin_awaited_turn`), and so ends in that turn's cleanup step.
    DuringNextTurn,
    /// "Until your next upkeep": it ends as that player's next upkeep step begins.
    NextUpkeep,
    /// "For as long as they're the monarch": it ends as that player is no longer the monarch
    /// (`State::take_designation`).
    Monarch,
    /// "Until that player's next untap step": it ends as that player's next untap step begins, and
    /// not as one is skipped.
    NextUntapStep,
    /// "Until end of combat on your next turn", before that turn has begun: as that player's next
    /// turn begins it becomes [`Duration::EndOfThisTurnsCombat`](super::Duration)
    /// (`State::shorten`).
    NextTurnsCombat,
    /// "Until the end of your next upkeep", before that step has begun: as that player's next upkeep
    /// begins it becomes [`Duration::EndOfThisUpkeep`](super::Duration) (`State::shorten`).
    EndOfNextUpkeep,
}

impl SeatBoundKind {
    /// Every kind, in order.
    const ALL: [SeatBoundKind; 11] = [
        SeatBoundKind::NextTurn,
        SeatBoundKind::NextEndStep,
        SeatBoundKind::YouControlSource,
        SeatBoundKind::YouControlSourceTapped,
        SeatBoundKind::EndOfNextTurn,
        SeatBoundKind::DuringNextTurn,
        SeatBoundKind::NextUpkeep,
        SeatBoundKind::Monarch,
        SeatBoundKind::NextUntapStep,
        SeatBoundKind::NextTurnsCombat,
        SeatBoundKind::EndOfNextUpkeep,
    ];
}

/// A duration that names a player: its kind and the seat, in one byte (kind * 6 + seat), a
/// fieldless enum so that the kernel's `Duration` keeps its one-byte niche layout. Build one
/// with [`SeatBound::new`] and read it with [`SeatBound::kind`] and [`SeatBound::seat`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[allow(
    missing_docs,
    reason = "each variant is its kind and seat, named in order"
)]
pub enum SeatBound {
    NextTurnP0,
    NextTurnP1,
    NextTurnP2,
    NextTurnP3,
    NextTurnP4,
    NextTurnP5,
    NextEndStepP0,
    NextEndStepP1,
    NextEndStepP2,
    NextEndStepP3,
    NextEndStepP4,
    NextEndStepP5,
    YouControlSourceP0,
    YouControlSourceP1,
    YouControlSourceP2,
    YouControlSourceP3,
    YouControlSourceP4,
    YouControlSourceP5,
    YouControlSourceTappedP0,
    YouControlSourceTappedP1,
    YouControlSourceTappedP2,
    YouControlSourceTappedP3,
    YouControlSourceTappedP4,
    YouControlSourceTappedP5,
    EndOfNextTurnP0,
    EndOfNextTurnP1,
    EndOfNextTurnP2,
    EndOfNextTurnP3,
    EndOfNextTurnP4,
    EndOfNextTurnP5,
    DuringNextTurnP0,
    DuringNextTurnP1,
    DuringNextTurnP2,
    DuringNextTurnP3,
    DuringNextTurnP4,
    DuringNextTurnP5,
    NextUpkeepP0,
    NextUpkeepP1,
    NextUpkeepP2,
    NextUpkeepP3,
    NextUpkeepP4,
    NextUpkeepP5,
    MonarchP0,
    MonarchP1,
    MonarchP2,
    MonarchP3,
    MonarchP4,
    MonarchP5,
    NextUntapStepP0,
    NextUntapStepP1,
    NextUntapStepP2,
    NextUntapStepP3,
    NextUntapStepP4,
    NextUntapStepP5,
    NextTurnsCombatP0,
    NextTurnsCombatP1,
    NextTurnsCombatP2,
    NextTurnsCombatP3,
    NextTurnsCombatP4,
    NextTurnsCombatP5,
    EndOfNextUpkeepP0,
    EndOfNextUpkeepP1,
    EndOfNextUpkeepP2,
    EndOfNextUpkeepP3,
    EndOfNextUpkeepP4,
    EndOfNextUpkeepP5,
}

impl SeatBound {
    /// Every value, in order of its byte.
    const ALL: [SeatBound; SeatBoundKind::ALL.len() * Seat::MAX] = [
        SeatBound::NextTurnP0,
        SeatBound::NextTurnP1,
        SeatBound::NextTurnP2,
        SeatBound::NextTurnP3,
        SeatBound::NextTurnP4,
        SeatBound::NextTurnP5,
        SeatBound::NextEndStepP0,
        SeatBound::NextEndStepP1,
        SeatBound::NextEndStepP2,
        SeatBound::NextEndStepP3,
        SeatBound::NextEndStepP4,
        SeatBound::NextEndStepP5,
        SeatBound::YouControlSourceP0,
        SeatBound::YouControlSourceP1,
        SeatBound::YouControlSourceP2,
        SeatBound::YouControlSourceP3,
        SeatBound::YouControlSourceP4,
        SeatBound::YouControlSourceP5,
        SeatBound::YouControlSourceTappedP0,
        SeatBound::YouControlSourceTappedP1,
        SeatBound::YouControlSourceTappedP2,
        SeatBound::YouControlSourceTappedP3,
        SeatBound::YouControlSourceTappedP4,
        SeatBound::YouControlSourceTappedP5,
        SeatBound::EndOfNextTurnP0,
        SeatBound::EndOfNextTurnP1,
        SeatBound::EndOfNextTurnP2,
        SeatBound::EndOfNextTurnP3,
        SeatBound::EndOfNextTurnP4,
        SeatBound::EndOfNextTurnP5,
        SeatBound::DuringNextTurnP0,
        SeatBound::DuringNextTurnP1,
        SeatBound::DuringNextTurnP2,
        SeatBound::DuringNextTurnP3,
        SeatBound::DuringNextTurnP4,
        SeatBound::DuringNextTurnP5,
        SeatBound::NextUpkeepP0,
        SeatBound::NextUpkeepP1,
        SeatBound::NextUpkeepP2,
        SeatBound::NextUpkeepP3,
        SeatBound::NextUpkeepP4,
        SeatBound::NextUpkeepP5,
        SeatBound::MonarchP0,
        SeatBound::MonarchP1,
        SeatBound::MonarchP2,
        SeatBound::MonarchP3,
        SeatBound::MonarchP4,
        SeatBound::MonarchP5,
        SeatBound::NextUntapStepP0,
        SeatBound::NextUntapStepP1,
        SeatBound::NextUntapStepP2,
        SeatBound::NextUntapStepP3,
        SeatBound::NextUntapStepP4,
        SeatBound::NextUntapStepP5,
        SeatBound::NextTurnsCombatP0,
        SeatBound::NextTurnsCombatP1,
        SeatBound::NextTurnsCombatP2,
        SeatBound::NextTurnsCombatP3,
        SeatBound::NextTurnsCombatP4,
        SeatBound::NextTurnsCombatP5,
        SeatBound::EndOfNextUpkeepP0,
        SeatBound::EndOfNextUpkeepP1,
        SeatBound::EndOfNextUpkeepP2,
        SeatBound::EndOfNextUpkeepP3,
        SeatBound::EndOfNextUpkeepP4,
        SeatBound::EndOfNextUpkeepP5,
    ];

    /// The duration of `kind` that names `seat`.
    #[inline]
    #[must_use]
    pub const fn new(kind: SeatBoundKind, seat: Seat) -> SeatBound {
        Self::ALL[kind as usize * Seat::MAX + seat as usize]
    }

    /// What the duration waits for.
    #[inline]
    #[must_use]
    pub const fn kind(self) -> SeatBoundKind {
        SeatBoundKind::ALL[self as usize / Seat::MAX]
    }

    /// The player the duration names.
    #[inline]
    #[must_use]
    pub const fn seat(self) -> Seat {
        Seat::ALL[self as usize % Seat::MAX]
    }
}

#[cfg(test)]
mod tests {
    use std::hash::{Hash, Hasher};

    use super::{SeatBound, SeatBoundKind};
    use crate::ids::Seat;
    use crate::store::Duration;

    /// The kernel's duration before durations other than "until your next turn" could name a
    /// player, with the `Hash` it derived.
    #[derive(Hash)]
    enum Old {
        EndOfTurn,
        UntilYourNextTurn(Seat),
        Indefinite,
        WhileControlled,
        WhileAttached,
    }

    /// The bytes a value's `Hash` writes.
    fn hashed(value: &impl Hash) -> Vec<u8> {
        struct Bytes(Vec<u8>);
        impl Hasher for Bytes {
            fn finish(&self) -> u64 {
                0
            }
            fn write(&mut self, bytes: &[u8]) {
                self.0.extend_from_slice(bytes);
            }
        }
        let mut bytes = Bytes(Vec::new());
        value.hash(&mut bytes);
        bytes.0
    }

    #[test]
    fn every_old_duration_hashes_as_it_did() {
        let mut pairs = vec![
            (Old::EndOfTurn, Duration::EndOfTurn),
            (Old::Indefinite, Duration::Indefinite),
            (Old::WhileControlled, Duration::WhileControlled),
            (Old::WhileAttached, Duration::WhileAttached),
        ];
        for seat in Seat::ALL {
            pairs.push((
                Old::UntilYourNextTurn(seat),
                Duration::until_your_next_turn(seat),
            ));
        }
        for (old, new) in pairs {
            assert_eq!(hashed(&old), hashed(&new), "{new:?}");
        }
    }

    #[test]
    fn new_durations_hash_apart() {
        let mut all = vec![
            Duration::EndOfTurn,
            Duration::Indefinite,
            Duration::WhileControlled,
            Duration::WhileAttached,
            Duration::EndOfCombat,
            Duration::WhileSourceHere,
            Duration::UntilSourceLeaves,
            Duration::WhileSourceTapped,
            Duration::UntilAnotherExiled,
            Duration::UntilCastFromExile,
            Duration::WhileCounter,
            Duration::WhileHolderAttached,
            Duration::UntilNextEndStep,
            Duration::WhileTapped,
            Duration::WhileSuspected,
            Duration::ControllersNextCombat,
            Duration::ControllersNextTurn,
            Duration::WhileStaticApplies,
            Duration::WhileFullText,
            Duration::WhileMatches,
            Duration::UntilTurnedFaceDown,
            Duration::AddedCombat,
            Duration::EndOfNextTurn,
            Duration::UntilPlayerCasts,
            Duration::WhileTopOfLibrary,
            Duration::EndOfThisTurnsCombat,
            Duration::EndOfThisUpkeep,
            Duration::WhileSourceTappedAndMatches,
            Duration::EndOfTurnOrRolled,
            Duration::ControllersTurn,
        ];
        for bound in SeatBound::ALL {
            all.push(Duration::Seated(bound));
        }
        let bytes: Vec<_> = all.iter().map(hashed).collect();
        for (i, a) in bytes.iter().enumerate() {
            for (j, b) in bytes.iter().enumerate() {
                assert_eq!(i == j, a == b, "{:?} and {:?}", all[i], all[j]);
            }
        }
    }

    #[test]
    fn a_seat_bound_reads_back_its_kind_and_seat() {
        for kind in SeatBoundKind::ALL {
            for seat in Seat::ALL {
                let bound = SeatBound::new(kind, seat);
                assert_eq!((bound.kind(), bound.seat()), (kind, seat));
                assert_eq!(
                    Duration::Seated(bound).seated(),
                    Some((kind, seat)),
                    "{bound:?}"
                );
            }
        }
        assert_eq!(Duration::EndOfCombat.seated(), None);
        assert_eq!(size_of::<Duration>(), 1);
    }
}
