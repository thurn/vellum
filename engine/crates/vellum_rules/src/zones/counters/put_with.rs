//! The permanents an object put a counter on, which its own abilities name later, even once the
//! object has left ([`Objects::NotedByThisStill`]).
//!
//! Implements: none. Keeps a link from each permanent to that object (see CR 607.2a).

use vellum_card::{CounterKind, Node, Objects};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::{AbilityRef, LinkKind, ObjectRef, State, TriggeredAbility};
use crate::table::{Capability, GameTable};
use crate::zones::linked;

/// The source of what is resolving, if an ability of its face names what it put counters of `kind`
/// on. One test in a game with no such card.
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face whose ability is resolving, wherever its object is now"
)]
fn noting<L: Layout>(run: &mut Run<'_, '_, L>, kind: CounterKind) -> Option<ObjectRef<L>> {
    if !run.game().table.can(Capability::LinksCountersPut) {
        return None;
    }
    let (card, face, _) = run.resolution().text();
    let source = run.resolution().source()?;
    let mut names = false;
    for ability in run.game().table.def(card).face(face).abilities {
        ability.walk(&mut |node| {
            names |= matches!(node, Node::Objects(Objects::NotedByThisStill(k)) if *k == kind);
        });
    }
    names.then_some(source)
}

/// Notes that what is resolving put a counter of `kind` on each of `got`.
pub(super) fn put<L: Layout>(
    run: &mut Run<'_, '_, L>,
    kind: CounterKind,
    got: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let Some(source) = noting(run, kind) else {
        return Ok(());
    };
    let link = LinkKind::CounterPutBy;
    let new = got & !run.state().linked(link, source);
    linked::link(run.game(), new, source, link)
}

/// Ends the notes of the source of what is resolving on each of `lost`, from which it removed a
/// counter of `kind`.
pub(super) fn removed<L: Layout>(
    run: &mut Run<'_, '_, L>,
    kind: CounterKind,
    lost: Bitboard<L::Slot>,
) {
    if let Some(source) = noting(run, kind) {
        run.game()
            .state
            .unlink(LinkKind::CounterPutBy, lost, source);
    }
}

/// Whether the ability `of` names what its source put counters on, and there is nothing left that it
/// could name. A permanent that is phased out may phase in, so it counts here.
pub(crate) fn names_none_left<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
) -> bool {
    let mut names = false;
    crate::stack::trigger::ability(t, of).walk(&mut |node| {
        names |= matches!(node, Node::Objects(Objects::NotedByThisStill(_)));
    });
    names
        && of
            .source
            .is_none_or(|source| s.linked(LinkKind::CounterPutBy, source).is_empty())
}
