//! A creature that comes to block an attacking creature without being declared as a blocker: one put
//! onto the battlefield blocking (see [CR 509.4]), or a blocking creature moved to another attacker.
//!
//! [CR 509.4]: https://yawgatog.com/resources/magic-rules/#R5094
//!
//! Implements: none. The callers and `combat::banding` declare the rules.

use vellum_kernel::reference::Permanent;

use super::banding;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{Event, EventKind, Sink};
use crate::stack::trigger;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Has `blocker` block `attacker`, and with it each other creature of its band (see
/// [CR 702.22h]). Only the abilities that trigger on an attacker becoming blocked see it (see
/// [CR 509.3c]).
///
/// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
/// [CR 702.22h]: https://yawgatog.com/resources/magic-rules/#R70222h
#[cold]
#[inline(never)]
pub(crate) fn block_undeclared<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    blocker: Permanent<L>,
    attacker: Permanent<L>,
) -> Result<(), Full> {
    let blocked_before: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).is_blocked())
        .collect();
    s.declare_blocker(blocker);
    s.block(blocker, attacker)?;
    if t.can(Capability::Banding) {
        banding::spread_block(s, blocker, attacker)?;
    }
    let attackers_of = |s: &State<L>| -> Bitboard<L::Slot> {
        s.object(blocker.slot())
            .blocked_attackers()
            .iter()
            .collect()
    };
    if t.can(Capability::ReadsEarlierBlocks) {
        let mut attackers = s.permanents_in(attackers_of(s));
        while let Some(attacker) = s.next_permanent(&mut attackers) {
            s.remember_block_pair(blocker, attacker)?;
        }
    }
    // A static ability may ask which creatures are blocking.
    layers::refresh(s, t, sink)?;
    if !t.listens_anywhere().hears(EventKind::Blocked) {
        return Ok(());
    }
    let mut attackers = s.permanents_in(attackers_of(s));
    while let Some(attacker) = s.next_permanent(&mut attackers) {
        let event = Event::Blocked {
            attacker: s.object_ref(attacker.slot()),
            blocker: s.object_ref(blocker.slot()),
            first_for_attacker: !blocked_before.contains(attacker.slot()),
            first_for_blocker: false,
            declared: false,
        };
        trigger::match_event(s, t, &event)?;
    }
    Ok(())
}
