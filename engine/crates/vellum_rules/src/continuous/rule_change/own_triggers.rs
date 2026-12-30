//! The creature tokens that their controller's own triggered abilities can't make them sacrifice or
//! exile, as The Master, Multiplied says.
//!
//! Implements: none. The sacrifice and exile modules declare those actions.

use vellum_card::Types;

use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, StackEntry, StackItem, State};
use crate::table::GameTable;

/// Those of `objects` that `resolving` can have sacrificed or exiled. "Triggered abilities you
/// control can't cause you to sacrifice or exile creature tokens you control" takes out the tokens
/// of its controller while it is a triggered ability, a delayed one included (see [CR 101.2]):
/// "When a rule or effect allows or directs something to happen, and another effect states that it
/// can't happen, the "can't" effect takes precedence." The cost of a spell or an activated ability
/// is not asked about, a mana ability activated while the trigger resolves among them, because the
/// trigger does not cause its payment. One test while no card of the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn without_protected_tokens<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    resolving: &StackEntry<L>,
    objects: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let of_kind = t.rules_of(RuleKind::ProtectsTokensFromOwnTriggers);
    if of_kind.is_empty() {
        objects
    } else {
        unprotected(s, t, resolving, objects, of_kind)
    }
}

/// [`without_protected_tokens`] in a game whose cards say it.
#[cold]
#[inline(never)]
fn unprotected<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    resolving: &StackEntry<L>,
    objects: Bitboard<L::Slot>,
    of_kind: Rules,
) -> Bitboard<L::Slot> {
    let you = resolving.controller();
    if !matches!(resolving.item, StackItem::Triggered { .. })
        || s.rules_for(you).common(of_kind).is_empty()
    {
        return objects;
    }
    objects.filter(|slot| {
        let object = s.object(slot);
        !(object.is_token()
            && object.on_battlefield()
            && s.controller(slot) == you
            && s.types(t, slot).contains(Types::CREATURE))
    })
}
