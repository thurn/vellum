//! What a cost asks that few abilities' costs do: mana that the text works out, and what a granted
//! ability's cost asks.

use super::{Cost, CostAction, CostPart, Removed, kinds};
use crate::Amount;
use crate::counter::CounterKind;
use crate::effect::Players;

impl Cost {
    /// Whether its mana is the mana cost of the card with the ability ([`CostPart::ItsManaCost`]).
    #[inline]
    pub fn is_its_mana_cost(&self) -> bool {
        self.kinds & kinds::OTHER != 0 && self.parts.contains(&CostPart::ItsManaCost)
    }

    /// Whether its mana is the mana cost of the card that it exiles
    /// ([`CostPart::PaidCardManaCost`]).
    #[inline]
    pub fn is_paid_card_mana_cost(&self) -> bool {
        self.kinds & kinds::OTHER != 0 && self.parts.contains(&CostPart::PaidCardManaCost)
    }

    /// The object whose mana cost it asks for ([`CostPart::ManaCostOf`]).
    #[inline]
    pub fn mana_cost_of(&self) -> Option<&'static crate::Objects> {
        if self.kinds & kinds::OTHER == 0 {
            return None;
        }
        self.parts.iter().find_map(|part| {
            if let CostPart::ManaCostOf(objects) = part {
                Some(*objects)
            } else {
                None
            }
        })
    }

    /// The amounts of generic mana that it asks for beside [`Cost::mana`]
    /// ([`CostPart::GenericMana`]).
    #[inline]
    pub fn generic_amounts(&self) -> impl Iterator<Item = &'static Amount> {
        let parts = if self.kinds & kinds::OTHER == 0 {
            &[]
        } else {
            self.parts
        };
        parts.iter().filter_map(|part| {
            if let CostPart::GenericMana(amount) = part {
                Some(*amount)
            } else {
                None
            }
        })
    }

    /// Those of [`Cost::generic_amounts`] that read the target of the ability: "X is twice the mana
    /// value of that spell." The total cost is known only once the target is chosen (see CR 601.2f).
    /// Reflecting Mirror.
    pub fn aimed_amounts(&self) -> impl Iterator<Item = &'static Amount> {
        self.generic_amounts().filter(|amount| {
            let mut aimed = false;
            amount.walk(&mut |node| {
                aimed |= matches!(node, crate::walk::Node::Objects(crate::Objects::Target(_)));
            });
            aimed
        })
    }

    /// Whether what it asks for depends on the ability's target ([`Cost::aimed_amounts`]).
    #[inline]
    pub fn reads_target(&self) -> bool {
        self.kinds & kinds::OTHER != 0 && self.aimed_amounts().next().is_some()
    }

    /// Whether one of those amounts reads the opponent chosen as the ability is announced
    /// ([`Players::ChosenForCost`]).
    pub fn names_chosen_opponent(&self) -> bool {
        self.generic_amounts().any(|amount| {
            let mut names = false;
            amount.walk(&mut |node| {
                names |= matches!(node, crate::walk::Node::Players(Players::ChosenForCost));
            });
            names
        })
    }

    /// The kind of the counters that a part removes all of from the permanent that granted the
    /// ability ([`CostPart::remove_all_from_granter`]).
    pub fn removes_all_from_granter(&self) -> Option<CounterKind> {
        self.parts.iter().find_map(|part| {
            if let CostPart::Granter(CostAction::RemoveCounters(Some(kind), Removed::All)) = part {
                Some(*kind)
            } else {
                None
            }
        })
    }

    /// Whether a part exiles, taps, sacrifices or unattaches the permanent that granted the ability
    /// ([`CostPart::Granter`]).
    #[inline]
    pub fn takes_granter(&self) -> bool {
        self.kinds & kinds::OTHER != 0
            && (self.parts.iter()).any(|part| matches!(part, CostPart::Granter(_)))
    }

    /// The filter of the attached object to unattach from the source
    /// ([`CostPart::UnattachFromSource`]), if the cost has one.
    #[inline]
    pub fn unattach_from_source(&self) -> Option<&'static crate::Filter> {
        if self.kinds & kinds::OTHER == 0 {
            return None;
        }
        self.parts.iter().find_map(|part| {
            if let CostPart::UnattachFromSource(filter) = part {
                Some(*filter)
            } else {
                None
            }
        })
    }
}
