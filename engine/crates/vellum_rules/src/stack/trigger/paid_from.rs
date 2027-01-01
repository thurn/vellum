//! What triggers as a spell or an activated ability is paid for with mana from a permanent of some
//! subtype ([`vellum_card::ManaEvent::PaidFromSubtype`]): "Whenever an opponent casts a spell or
//! activates an ability, if mana from a Treasure was spent to cast it or activate it" (see
//! [CR 106.3]): "If mana is produced by an ability, the source of that mana is the source of that
//! ability".
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
//!
//! And what triggers on an ability activated by spending some amount of mana
//! ([`vellum_card::ManaEvent::ActivatesSpending`]).
//!
//! Implements: none. The mana module notes the marks, and others own casting and activating.

use vellum_card::{Act, Acts, ManaEvent, Players, Trigger, TriggerEvent};
use vellum_kernel::Number as _;
use vellum_kernel::listener::ClassifiedTrigger;
use vellum_kernel::mana_memory::marks::ManaMark;

use super::subject::MatchSubject;
use super::{MatchedEvent, TriggerInfo, ability, match_built};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, Sink};
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};

/// Matches `player` having cast a spell or activated an ability with mana that has each of `marks`,
/// a bit each: once for each mark, however much such mana was spent. Zero work where there is none.
///
/// The ability triggers as the spell becomes cast (see [CR 601.2i]): "Any abilities that trigger
/// when a spell is cast or put onto the stack trigger at this time." An ability becomes activated
/// at the same point (see CR 602.2b). Its "if" is checked now, and what was spent can't change
/// before it resolves (see CR 603.4).
///
/// The price of a mana ability is matched as it is paid, before the ability's other costs. Those take
/// only the payer's own permanents, and no card's ability watches its own controller's payments, so
/// none that would trigger can have left by then.
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
#[inline]
pub(crate) fn paid_from<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    marks: u8,
) -> Result<(), Full> {
    if marks == 0 || !t.listens_anywhere().hears(EventKind::Acted) {
        return Ok(());
    }
    match_marks(s, t, sink, player, marks)
}

#[cold]
#[inline(never)]
fn match_marks<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    marks: u8,
) -> Result<(), Full> {
    // The payment may have changed what is in force, as a Treasure sacrificed for mana does.
    crate::continuous::layers::refresh(s, t, sink)?;
    for mark in (0u8..8).filter(|mark| marks & (1 << mark) != 0) {
        match_built(
            s,
            t,
            &MatchedEvent::Acted {
                act: Act::PaysFromSubtype,
                player,
                by: None,
                object: None,
                before: L::Count::ZERO,
                after: L::Count::ZERO,
                amount: L::Count::from(mark),
            },
        )?;
    }
    Ok(())
}

/// Whether an ability that triggers on what paid for something fires on `act` of `player`, and with
/// what. One about mana from a permanent of a subtype asks for a payment with mana whose mark has the
/// number `amount`. One about how much mana was spent to activate an ability asks for an activation
/// that `spent` at least so much, and records the ability, which is on top of the stack and has its
/// source in `object`.
pub(super) fn fires<L: Layout>(
    subject: &MatchSubject<'_, L>,
    classified: &ClassifiedTrigger,
    (act, player, object): (Act, Seat, Option<ObjectRef<L>>),
    (spent, amount): (L::Count, L::Count),
) -> Option<TriggerInfo<L>> {
    if let ClassifiedTrigger::ActivatedSpending(n) = *classified {
        return (Acts::ACTIVATIONS.has(act) && spent >= L::Count::from(n)).then(|| {
            TriggerInfo::new(object, player, L::Count::ZERO)
                .with_stack_entry(subject.state.stack().len() - 1)
        });
    }
    let ClassifiedTrigger::PaidFrom(from) = *classified else {
        return None;
    };
    let asked = subject.table.mana_mark(ManaMark::Subtype(from))?;
    (act == Act::PaysFromSubtype && amount == L::Count::from(asked))
        .then(|| TriggerInfo::new(None, player, L::Count::ZERO))
}

/// Whether an ability, on the battlefield or delayed, waits to see how much mana `player` spends
/// to activate an ability: "Whenever you activate an ability that isn't a mana ability by
/// spending four or more mana to activate it".
#[cold]
#[inline(never)]
pub(crate) fn watches_activation_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> bool {
    if !t.can(Capability::CountsActivationMana) {
        return false;
    }
    // "You" is the controller of the ability that watches; any other set may hold `player`.
    let watches = |trigger: &Trigger, controller: Seat| {
        (trigger.whose != Players::You || controller == player)
            && trigger
                .events()
                .any(|e| matches!(e.event, TriggerEvent::Mana(ManaEvent::ActivatesSpending(_))))
    };
    let delayed = s.delayed().iter().any(|d| {
        ability(t, &d.of)
            .trigger()
            .is_some_and(|trigger| watches(trigger, d.of.controller.seat()))
    });
    delayed
        || s.battlefield().iter().any(|&slot| {
            let (card, face) = s.definition(slot).record(t);
            (t.listeners(card, face, EventKind::Acted))
                .any(|l| s.has_ability(slot, l.ability) && watches(l.trigger, s.controller(slot)))
        })
}
