//! Walking a part of a cost.

use super::{Node, Visit};
use crate::cost::{Cost, CostAction, CostPart, Removed};
use crate::effect::Objects;

impl CostPart {
    pub fn walk(&self, visit: Visit) {
        match self {
            CostPart::This(CostAction::PutCounters(kind, _)) => visit(Node::PlacedCounter(*kind)),
            CostPart::This(CostAction::RemoveCounters(_, Removed::For(amount))) => {
                amount.walk(visit);
            }
            CostPart::This(_)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::Life(_)
            | CostPart::LifeX
            | CostPart::OpponentGainsLife(_)
            | CostPart::EachOtherPlayerGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::PayCounters(..)
            | CostPart::PayCountersX(_)
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::StickerKicker
            | CostPart::SpendOnlyOnXColors(_)
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::PaidCardManaCost
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::RollDie(_) => {}
            CostPart::Granter(_) => visit(Node::Objects(&Objects::Granter)),
            CostPart::UnattachFromSource(filter) => filter.walk(visit),
            CostPart::LifeFor(amount)
            | CostPart::GenericFor(amount)
            | CostPart::GenericMana(amount)
            | CostPart::PayCountersFor(_, amount)
            | CostPart::ManaForEach(_, amount) => amount.walk(visit),
            CostPart::Chosen(action, chosen) => {
                if let CostAction::PutCounters(kind, _) | CostAction::PutXCounters(kind) = action {
                    visit(Node::PlacedCounter(*kind));
                }
                // "Sacrifice another": the others of the source.
                if chosen.other {
                    visit(Node::Objects(&Objects::Other(&Objects::This)));
                }
                if *action == CostAction::PutExiledWithThis {
                    visit(Node::Objects(&Objects::ExiledWithThis));
                }
                chosen.filter.walk(visit);
            }
            CostPart::Materials(chosen) => chosen.filter.walk(visit),
            CostPart::ExileTopOfGraveyard { filter, .. } => filter.walk(visit),
            CostPart::Choose(objects) | CostPart::ManaCostOf(objects) => objects.walk(visit),
            CostPart::Behold(quality)
            | CostPart::BeholdAndExile(quality)
            | CostPart::BeholdMany {
                filter: quality, ..
            }
            | CostPart::ManaForOthersInGraveyard(quality) => {
                quality.walk(visit);
            }
            CostPart::OneOf(costs) => {
                for part in costs.iter().flat_map(Cost::parts) {
                    part.walk(visit);
                }
            }
        }
    }
}
