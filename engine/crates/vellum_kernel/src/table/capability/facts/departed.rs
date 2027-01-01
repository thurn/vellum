//! What a game keeps of an object that leaves before an ability that reads it resolves.
//!
//! Implements: none. Finds the state a game's abilities read.

use vellum_card::{Condition, Filter, Node, Objects};

use super::{Capabilities, Capability};

/// Keep the object a condition tests, even when another effect removes it before
/// resolution (see CR 608.2h): "including the source of the ability itself". The same goes for
/// the name of the source, which Cylian Sunsinger compares with other creatures' and, with
/// `works_on_stack`, a spell's ripple compares with the revealed cards'.
pub(super) fn departed_characteristics(node: Node<'_>, works_on_stack: bool) -> Capabilities {
    if matches!(node, Node::Filter(Filter::SameNameAs(Objects::This))) {
        return if works_on_stack {
            Capability::ReadsDepartedSpell.bit()
        } else {
            // The filter of a target has the source passed to it.
            Capability::ReadsSourceStats.bit() | Capability::ManaValueAmount.bit()
        };
    }
    if matches!(
        node,
        Node::Filter(Filter::SameNameAs(Objects::ExiledWithThis))
    ) {
        // The filter of a target has the source passed to it, whose links outlast it.
        return Capability::ManaValueAmount.bit();
    }
    if let Node::Condition(Condition::StrictlyGreatestPower(objects)) = node {
        if *objects == Objects::This {
            return Capability::ReadsSourceStats.bit();
        }
        if *objects == Objects::TriggeredOn {
            return Capability::ReadsTriggeringController.bit();
        }
    }
    if let Node::Condition(Condition::Is(objects, filter)) = node
        && crate::last_known::reads_characteristics(filter)
    {
        if *objects == Objects::This {
            return Capability::ReadsSourceStats.bit();
        }
        if *objects == Objects::TriggeredOn {
            return Capability::ReadsTriggeringController.bit();
        }
    }
    if let Node::Condition(Condition::Is(Objects::TriggeredOn, filter)) = node
        && crate::last_known::reads_counter_filter(filter)
    {
        return Capability::ReadsTriggeringController.bit();
    }
    Capabilities::NONE
}
