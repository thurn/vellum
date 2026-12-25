//! What a permanent spell leaves behind as it becomes a permanent: the records that named the
//! spell, and the delayed abilities of the casting options it paid.
//!
//! Implements: none. Carries out CR 608.3 and CR 702.109, which its parent module declares.

use crate::bitboard::Bitboard;
use crate::card::{Face, OptionTrigger};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{AbilityRef, StackEntry, State, TriggeredAbility};
use crate::table::{Capability, GameTable};

/// Updates records that refer to a spell and schedules paid casting options' delayed
/// abilities as it becomes a permanent ([CR 608.3g]): "that delayed triggered ability is
/// created as that permanent is put onto the battlefield". Dash refers to "the permanent
/// this spell becomes" ([CR 702.109a]), as does warp (see [CR 702.185a]), so the ability
/// carries the new object's reference.
///
/// [CR 608.3g]: https://yawgatog.com/resources/magic-rules/#R6083g
/// [CR 702.109a]: https://yawgatog.com/resources/magic-rules/#R702109a
/// [CR 702.185a]: https://yawgatog.com/resources/magic-rules/#R702185a
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    face: &Face,
    entry: &StackEntry<L>,
) -> Result<(), Full> {
    let spell = entry.spell().expect("a resolving permanent spell");
    let Some(permanent) = s.permanent_at(spell.slot) else {
        return Ok(());
    };
    if t.can(Capability::ReadsConvokers) {
        s.repoint_convoked(spell, permanent.into());
    }
    // See CR 607.2q: the cards delve exiled are exiled with the permanent the spell became.
    if t.can(Capability::PaysWithObjects) {
        s.repoint_exiled_with(spell, permanent.into());
    }
    if t.can(Capability::CastResolutionTriggers) {
        // See CR 603.7d: "If a spell creates a delayed triggered ability, the source of that
        // delayed triggered ability is that spell."
        let mut delay = |ability| {
            s.delay_trigger(
                sink,
                AbilityRef {
                    source: Some(spell),
                    card: entry.card(),
                    face: entry.face(),
                    ability,
                    controller: entry.controller().into(),
                },
                L::Count::default(),
                Bitboard::single(permanent.slot()),
                None,
            )
        };
        for index in entry.costs().indices() {
            if let Some((OptionTrigger::Resolution, _)) = face.casting[index.index()].trigger() {
                delay(TriggeredAbility::from_casting(index))?;
            }
        }
        // See CR 702.185a: the warp a rule change gave the card is of the spell too.
        if entry.costs().pays_granted_warp(t.keyed_grants()) {
            delay(TriggeredAbility::given_warp())?;
        }
    }
    Ok(())
}
