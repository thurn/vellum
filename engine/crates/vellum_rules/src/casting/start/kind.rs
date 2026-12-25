//! The kind of spell an offer lets a card be cast as ([`vellum_card::CastTerms::spell`]):
//! "you may cast a permanent spell from your hand".
//!
//! Implements: none. The start module declares the rules of offers to cast (CR 608.2g).

use vellum_card::{FaceIx, Filter};

use crate::card::{Face, Types};
use crate::continuous::rule_change::accepts;
use crate::decision::{OPTIONS, Opt};
use crate::layout::{Layout, Table};
use crate::state::State;
use crate::table::GameTable;
use crate::words::Words;

/// Keeps the options of `options` that cast a spell of `kind`, and passing. As
/// [CR 601.3e](https://yawgatog.com/resources/magic-rules/#R6013e) says, "If a rule or effect
/// states that only an alternative set of characteristics or a subset of characteristics are
/// considered to determine if a card or copy of a card is legal to cast, those alternative
/// characteristics replace the object’s characteristics prior to determining whether the
/// player may begin to cast it." So each face is read as the spell it would be, whatever the
/// card is. A land is played, not cast, so no kind of spell covers it.
#[cold]
#[inline(never)]
pub(super) fn retain_kind<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    options: &mut L::Queue<Opt<L>, OPTIONS>,
    kind: Filter,
) {
    options.retain(|option| match *option {
        Opt::Cast { slot, face, .. } => s
            .card_def(t, slot)
            .is_some_and(|def| is_kind(s, t, slot, def.face(face), kind)),
        _ => matches!(option, Opt::Pass),
    });
}

/// Whether the spell `face` of the card in `slot` would be passes `kind`.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "every other filter the card check admits reads the face alone"
)]
fn is_kind<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    kind: Filter,
) -> bool {
    let is = |kind| is_kind(s, t, slot, face, kind);
    match kind {
        Filter::Not(inner) => !is(*inner),
        Filter::All(kinds) => kinds.iter().all(|&kind| is(kind)),
        Filter::AnyOf(kinds) => kinds.iter().any(|&kind| is(kind)),
        // A creature spell also has the creature types its card has wherever it is, as a
        // changeling has every one (see CR 702.73a).
        Filter::SubtypeWord(word) => {
            accepts(kind, face, 0)
                || face.types.intersects(Types::CREATURE.union(Types::KINDRED))
                    && s.has_subtype(t, slot, word.read(&Words::NONE))
        }
        _ => accepts(kind, face, 0),
    }
}
