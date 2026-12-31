//! What one instruction of an effect did, which the next can read.
//!
//! Implements: none. The interpreter's record between instructions.

use vellum_kernel::Number as _;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;

/// What the instruction before did (`vellum_card`'s `effect` module, "What the instruction
/// before did"): the objects it acted on, as they are now, how many or how much it did, and
/// whether it did anything.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Outcome<L: Layout> {
    pub(crate) objects: Bitboard<L::Slot>,
    pub(crate) number: L::Count,
    /// The nontoken permanents this instruction exiled, counted as they left the battlefield.
    pub(crate) exiled_nontokens: L::Count,
    pub(crate) did: bool,
    pub(crate) hidden: bool,
    /// The players the instruction singled out: those who didn't win the subgame it played
    /// ([`vellum_card::Players::SubgameNonwinners`]), or the opponent its controller clashed with
    /// ([`vellum_card::Players::ClashOpponent`]).
    pub(crate) players: PlayerSet,
    /// The card an [`vellum_card::Effect::RevealUntil`] stopped at, which
    /// [`Objects::LastOfThose`] names. Every other instruction leaves it `None`.
    pub(crate) last: Option<L::Slot>,
    /// Those of `objects` an [`vellum_card::Effect::AddCounters`] put counters on, which
    /// [`Objects::GotCounters`] names. Every other instruction leaves it empty.
    pub(crate) got_counters: Bitboard<L::Slot>,
}

impl<L: Layout> Outcome<L> {
    /// The outcome of an instruction that did nothing.
    pub(crate) const NOTHING: Outcome<L> = Outcome {
        objects: Bitboard::EMPTY,
        number: L::Count::ZERO,
        exiled_nontokens: L::Count::ZERO,
        did: false,
        hidden: false,
        players: PlayerSet::NOBODY,
        last: None,
        got_counters: Bitboard::EMPTY,
    };

    /// The outcome of an instruction that acted on `objects`, counting any stacked tokens by
    /// their multiplicity in `s`.
    pub(crate) fn acted_on(s: &State<L>, objects: Bitboard<L::Slot>) -> Outcome<L> {
        let count = i64::try_from(s.each_token(objects).count())
            .expect("a token count is at most i64::MAX");
        Outcome {
            objects,
            number: L::Count::try_from_i64(count).expect("a layout's slot count fits in its Count"),
            did: count > 0,
            ..Self::NOTHING
        }
    }

    /// The outcome of an instruction that did `number` of something to `objects`.
    pub(crate) fn of(objects: Bitboard<L::Slot>, number: u32) -> Result<Outcome<L>, Full> {
        Ok(Self::of_count(
            objects,
            L::Count::try_from_i64(i64::from(number)).ok_or(Full::here())?,
        ))
    }

    /// The outcome of an instruction that did `number` of something to `objects`.
    pub(crate) fn of_count(objects: Bitboard<L::Slot>, number: L::Count) -> Outcome<L> {
        Outcome {
            objects,
            number,
            did: !number.is_zero(),
            ..Self::NOTHING
        }
    }

    /// This outcome and `other`'s together, as those of each player an instruction was done
    /// for.
    pub(crate) fn with(self, other: Outcome<L>) -> Result<Outcome<L>, Full> {
        Ok(Outcome {
            objects: self.objects | other.objects,
            number: self.number.checked_add(other.number).ok_or(Full::here())?,
            exiled_nontokens: self
                .exiled_nontokens
                .checked_add(other.exiled_nontokens)
                .ok_or(Full::here())?,
            did: self.did || other.did,
            hidden: self.hidden || other.hidden,
            players: self.players.union(other.players),
            last: other.last.or(self.last),
            got_counters: self.got_counters | other.got_counters,
        })
    }
}
