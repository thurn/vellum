//! The abilities that a casting option paid for a spell supplies and that trigger as the spell
//! becomes cast, as casualty's copy does.
//!
//! Implements: none. Queues the cast triggers that casting options supply.
//!
//! The casting machine (`steps`) owns CR 601.2i, and each option's own rule is cited where
//! the option defines its ability.

use crate::card::{CastingOption, Castings, OptionTrigger};
use crate::fixed::Full;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::Sink;
use crate::stack::trigger;
use crate::state::{
    AbilityRef, PendingTrigger, RuleKind, StackItem, State, TriggerInfo, TriggeredAbility,
};
use crate::table::GameTable;

use super::legal::given_conspire;

/// Puts the ability of each option paid for the spell being cast that triggers on the cast
/// ([`OptionTrigger::Cast`]) among the waiting triggered abilities (see [CR 601.2i]): "Any
/// abilities that trigger when a spell is cast or put onto the stack trigger at this time."
/// The spell is the ability's source, so its effect's "it" is the spell. Casualty X's carries X. Read only in a game
/// with an option that supplies an ability (`Capability::CastResolutionTriggers`).
///
/// An option that a rule change gave the spell ([`crate::card::Castings::granted`]) supplies its
/// ability only while the spell still has it: a permanent that gave it may have been sacrificed for
/// the spell, and then the spell doesn't have conspire or casualty as it becomes cast, although its
/// cost was paid. The instances a rule change gives are equal, so as many trigger as were paid and are still
/// given.
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "the options printed on the face being cast"
)]
pub(super) fn trigger_on_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let StackItem::Spell {
        object,
        controller,
        card,
        face,
        costs,
        ..
    } = super::steps::top(s).item
    else {
        return Ok(());
    };
    if !t.rules_of(RuleKind::GrantReplicate).is_empty() {
        super::given_replicate::trigger_on_cast(s, t, sink, object, controller, card, face)?;
    }
    if costs.is_empty() {
        return Ok(());
    }
    let cast_face = t.def(card).face(face);
    super::given_evoke::keep(s, t, object, cast_face, costs)?;
    super::given_blitz::keep(s, t, object, costs)?;
    super::given_offspring::keep(s, t, object, cast_face, costs)?;
    let is_given_copies = costs.granted_count(cast_face) > 0
        && !(t.rules_of(RuleKind::GrantConspire))
            .union(t.rules_of(RuleKind::GrantCasualty))
            .is_empty();
    // Of each keyword, as many as were paid for and are still given, in the order of the options.
    let mut lapsed = Castings::NONE;
    if is_given_copies {
        crate::continuous::layers::refresh(s, t, sink)?;
        lapsed = given_conspire::lapsed(s, t, controller, object.slot, cast_face, costs);
    }
    for index in costs.indices() {
        let option = cast_face.casting_option_with(index, t.keyed_grants());
        if !matches!(option.trigger(), Some((OptionTrigger::Cast, _))) {
            continue;
        }
        if lapsed.contains(index) {
            continue;
        }
        let amount = if matches!(option, CastingOption::CasualtyX { .. }) {
            super::parts::casualty_x(s, super::steps::top(s))?
        } else {
            L::Count::ZERO
        };
        let pending = PendingTrigger {
            of: AbilityRef {
                source: Some(object),
                card,
                face,
                ability: TriggeredAbility::from_casting(index),
                controller: controller.into(),
            },
            info: TriggerInfo::new(Some(object), controller, amount),
            words: None,
            batch: Default::default(),
        };
        trigger::enqueue(s, t, pending)?;
    }
    Ok(())
}
