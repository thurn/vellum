//! The arms of [`Filter`]'s evaluator that are read out of line: filters made of other filters
//! and the filters of a few mechanics, moved here so the parent module's match stays small.
//!
//! Implements: none. Moved arms of the filter evaluator; the parent module owns the rules.

use vellum_card::Words;

use super::{Evaluate, Filter, is_for};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::query::zone_characteristics::SoFar;
use crate::state::State;
use crate::table::GameTable;

/// Whether `o` is an unblocked attacking creature (see [CR 509.1h]): "one with no creatures
/// declared as blockers for it becomes an unblocked creature. This remains unchanged until
/// the creature is removed from combat, an effect says that it becomes blocked or unblocked,
/// or the combat phase ends". Before blockers are declared no attacker is either, so only
/// the steps from declare blockers to the end of combat have one.
///
/// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
#[cold]
#[inline(never)]
pub(super) fn unblocked<L: Layout>(s: &State<L>, o: &crate::object::Object<L>) -> bool {
    use crate::state::TurnStep;
    o.is_attacking()
        && !o.is_blocked()
        && matches!(
            s.turn().step(),
            TurnStep::DeclareBlockers
                | TurnStep::FirstStrikeDamage
                | TurnStep::CombatDamage
                | TurnStep::EndOfCombat
        )
}

/// [`Evaluate::matches_x`] for a filter made of other filters. Out of line: a loop that calls
/// back into `matches_x` keeps its operands in saved registers, and inlined there it made
/// every call save them, even for the single test most filters are.
#[inline(never)]
pub(super) fn combined<L: Layout>(
    filter: &Filter,
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    match *filter {
        Filter::Not(f) => !f.matches_x(s, t, slot, you, words, x),
        Filter::All(fs) => fs.iter().all(|f| f.matches_x(s, t, slot, you, words, x)),
        Filter::AnyOf(fs) => fs.iter().any(|f| f.matches_x(s, t, slot, you, words, x)),
        // The reader passes the power of the filter's source where it would pass X, as for
        // `ManaValueAtMostPower`.
        Filter::PowerLessThanThis => crate::layout::Number::to_i64(s.power(t, slot)) < i64::from(x),
        // See CR 702.112b: "Only permanents can be or become renowned." The mark ends with its
        // permanent, so a card elsewhere has none.
        Filter::Renowned => s.marks(slot).contains(crate::memos::ObjectMarks::RENOWNED),
        // See CR 702.95e: a creature that is no longer paired is unpaired, and a card off the
        // battlefield is never paired.
        Filter::Unpaired => s.paired_with(slot).is_none(),
        // See CR 701.54e: "is on the battlefield under your control and has the Ring-bearer
        // designation." The designation is a player's, so only its own player's control counts.
        Filter::RingBearer(players) => {
            s.object(slot).zone == vellum_card::Zone::Battlefield && {
                let controller = s.controller(slot);
                is_for(players, controller, you) && s.ring_bearer(controller) == Some(slot)
            }
        }
        Filter::FaceDown => s.object(slot).on_battlefield() && s.object(slot).face().is_face_down(),
        // See CR 702.171b: "Once a permanent has become saddled, it stays saddled until the end
        // of the turn or it leaves the battlefield." The mark ends with its permanent.
        Filter::Saddled => s.marks(slot).contains(crate::memos::ObjectMarks::SADDLED),
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::Attacking
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Tapped
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::ManaValueAtMost(_)
        | Filter::ManaCostIs(_)
        | Filter::PowerAtMost(_)
        | Filter::PowerAtLeast(_)
        | Filter::ToughnessAtMost(_)
        | Filter::ManaValueAtMostX
        | Filter::Keywords(_)
        | Filter::ManaValueAtMostPower
        | Filter::ManaValueIs(_)
        | Filter::ManaValueGreaterThan(_)
        | Filter::ManaValueAtMostOf(_)
        | Filter::SameNameAs(_)
        | Filter::HasChosenName
        | Filter::InZone(_) => filter.matches_x(s, t, slot, you, words, x),
    }
}

/// Whether the object in `slot`, which is not a permanent, passes `filter` read for `you`
/// through `words`, its characteristics being `so_far`: what the effects that reach other
/// zones applied before the one whose filter this is made of it ([`crate::query::zone_characteristics`]). A
/// filter that reads a characteristic an earlier effect changed sees the change, as the
/// layers find a static ability's set against the layers before it (see CR 613.1). Out of line,
/// apart from [`Evaluate::matches_x`]: only a game with such an effect comes here.
#[cold]
#[inline(never)]
pub(crate) fn passes_so_far<L: Layout>(
    filter: &Filter,
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    you: Seat,
    words: &Words,
    so_far: &SoFar,
) -> bool {
    let passes = |f: &Filter| passes_so_far(f, s, t, slot, you, words, so_far);
    match *filter {
        Filter::Types(types) => so_far.types.intersects(types),
        Filter::Supertypes(supertypes) => so_far.supertypes.intersects(supertypes),
        Filter::SubtypeWord(word) => so_far.subtypes.contains(t.subtypes(), word.read(words)),
        Filter::ColorWords(colors) => so_far.colors.intersects(colors.read(words)),
        Filter::Colorless => so_far.colors.is_empty(),
        Filter::Colored => !so_far.colors.is_empty(),
        Filter::Not(f) => !passes(f),
        Filter::All(fs) => fs.iter().all(passes),
        Filter::AnyOf(fs) => fs.iter().any(passes),
        // The rest read no characteristic an effect here changes.
        Filter::Any
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::Attacking
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Tapped
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::ManaValueAtMost(_)
        | Filter::ManaCostIs(_)
        | Filter::ManaValueAtMostX
        | Filter::Keywords(_)
        | Filter::ManaValueAtMostPower
        | Filter::PowerLessThanThis
        | Filter::Renowned
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Saddled
        | Filter::ManaValueIs(_)
        | Filter::ManaValueGreaterThan(_)
        | Filter::ManaValueAtMostOf(_)
        | Filter::SameNameAs(_)
        | Filter::HasChosenName
        | Filter::PowerAtMost(_)
        | Filter::PowerAtLeast(_)
        | Filter::ToughnessAtMost(_)
        | Filter::InZone(_) => filter.matches(s, t, slot, you, words),
    }
}
