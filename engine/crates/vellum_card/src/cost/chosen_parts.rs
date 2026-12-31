//! What a cost takes that its player chooses: the parts that name objects, whether one of those may
//! move, and how the objects are counted.

use super::{Chosen, Cost, CostAction, CostPart, Measure};
use crate::ids::Zone;

impl Cost {
    /// The chosen permanent or permanents a sacrifice part takes.
    pub fn chosen_sacrifice(&self) -> Option<&'static Chosen> {
        self.chooses().then(|| {
            self.parts.iter().find_map(|part| {
                let CostPart::Chosen(CostAction::Sacrifice, chosen) = part else {
                    return None;
                };
                Some(chosen)
            })
        })?
    }

    /// Whether it sacrifices its source and any number of other permanents
    /// ([`CostPart::sacrifice_any_number_of_others`]), which go to the graveyard together.
    pub fn sacrifices_this_and_others(&self) -> bool {
        self.does(CostAction::Sacrifice)
            && (self.chosen_sacrifice())
                .is_some_and(|chosen| chosen.other && chosen.measure == Measure::AtLeast(0))
    }

    /// The chosen permanent or permanents a return-to-hand part takes, as ninjutsu's does.
    pub fn chosen_return(&self) -> Option<&'static Chosen> {
        self.chooses().then(|| {
            self.parts.iter().find_map(|part| {
                let CostPart::Chosen(CostAction::ReturnToHand, chosen) = part else {
                    return None;
                };
                Some(chosen)
            })
        })?
    }

    /// The chosen permanent or permanents an exile part takes from the battlefield, as
    /// harness's "Exile a creature you control" does. Permanents that pay rather than mana are
    /// not among them.
    pub fn chosen_exile(&self) -> Option<&'static Chosen> {
        self.chooses().then(|| {
            self.parts.iter().find_map(|part| {
                let CostPart::Chosen(CostAction::Exile, chosen) = part else {
                    return None;
                };
                (chosen.zone == Zone::Battlefield
                    && !matches!(
                        chosen.measure,
                        Measure::ForGeneric(_) | Measure::ForGenericX | Measure::ForMana
                    ))
                .then_some(chosen)
            })
        })?
    }

    /// Whether paying it may move a permanent its player chooses off the battlefield (a
    /// sacrifice, an exile, a return to hand, craft's materials, or a choice of costs with one
    /// of them), untap permanents they choose ([`CostPart::untap_n`]), or take counters from
    /// permanents they choose. That permanent may make
    /// the mana first ([CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g): "Mana
    /// abilities must be activated before costs are paid."), so such a cost pays its mana
    /// before its other parts.
    #[inline]
    pub fn moves_chosen(&self) -> bool {
        (self.chooses() || self.pays_player_resources_or_chooses())
            && self.parts.iter().any(|part| match part {
                // Every action is named, so a new one must say whether it moves a permanent.
                CostPart::Chosen(action, _) => match action {
                    CostAction::Sacrifice
                    | CostAction::ReturnToHand
                    | CostAction::BeamUp { .. }
                    | CostAction::Untap
                    | CostAction::RemoveCounter(_)
                    | CostAction::RemoveCountersFromOne => true,
                    CostAction::Exile => self.chosen_exile().is_some(),
                    CostAction::Tap
                    | CostAction::Discard
                    | CostAction::Reveal
                    | CostAction::RevealChoice
                    | CostAction::RevealChosenOpponent
                    | CostAction::RemoveCounters(..)
                    | CostAction::PutCounters(..)
                    | CostAction::PutXCounters(_)
                    | CostAction::Choose
                    | CostAction::Exert
                    | CostAction::Unattach
                    | CostAction::Bottom
                    | CostAction::PutOnTop
                    | CostAction::Process
                    | CostAction::PutExiledWithThis
                    | CostAction::ExileAny
                    | CostAction::ExileFromOneGraveyard => false,
                },
                CostPart::Materials(_) | CostPart::BeholdAndExile(_) => true,
                CostPart::OneOf(costs) => Self::some_moves_chosen(costs),
                CostPart::This(_)
                | CostPart::Loyalty(_)
                | CostPart::LoyaltyX
                | CostPart::Life(_)
                | CostPart::PayCounters(..)
                | CostPart::PayCountersFor(..)
                | CostPart::PayCountersX(_)
                | CostPart::DiscardHand
                | CostPart::RevealHand
                | CostPart::GetPoison(_)
                | CostPart::StickerKicker
                | CostPart::Mill(_)
                | CostPart::ExileTop(_)
                | CostPart::ExileTopOfGraveyard { .. }
                | CostPart::LifeFor(_)
                | CostPart::LifeX
                | CostPart::GenericFor(_)
                | CostPart::ManaForOthersInGraveyard(_)
                | CostPart::ManaForEach(..)
                | CostPart::DiscardAtRandom(_)
                | CostPart::DiscardAtRandomX
                | CostPart::RollDie(_)
                | CostPart::SpendOnlyOnXColors(_)
                | CostPart::SpendOnlyOnX(_)
                | CostPart::ItsManaCost
                | CostPart::OpponentGainsLife(_)
                | CostPart::EachOtherPlayerGainsLife(_)
                | CostPart::TargetOpponentDraws(_)
                | CostPart::ManaCostOf(_)
                | CostPart::PaidCardManaCost
                | CostPart::GenericMana(_)
                | CostPart::Granter(_)
                | CostPart::UnattachFromSource(_)
                | CostPart::Choose(_)
                | CostPart::Behold(_)
                | CostPart::BeholdMany { .. } => false,
            })
    }

    /// [`Self::moves_chosen`] of any of `costs`, the alternatives of a choice of costs. Out of
    /// line, so that the question stays small for the costs with no choice.
    #[cold]
    #[inline(never)]
    fn some_moves_chosen(costs: &[Self]) -> bool {
        costs.iter().any(Self::moves_chosen)
    }

    /// Whether paying it may take cards from its payer's graveyard ([`CostPart::takes_from`]).
    pub fn takes_from_graveyard(&self) -> bool {
        (self.chooses() || self.pays_player_resources_or_chooses())
            && (self.parts.iter()).any(|part| part.takes_from(Zone::Graveyard))
    }

    /// The materials a craft cost takes ([`CostPart::Materials`]).
    pub fn materials(&self) -> Option<&'static Chosen> {
        self.chooses().then(|| {
            self.parts.iter().find_map(|part| {
                let CostPart::Materials(chosen) = part else {
                    return None;
                };
                Some(chosen)
            })
        })?
    }

    /// The measure of the objects its player chooses to pay it with, if it has such a part:
    /// of the first one. Crew keeps its printed power even with an alternate payment.
    #[inline]
    pub fn measure(&self) -> Option<Measure> {
        if !self.may_choose() {
            return None;
        }
        self.parts.iter().find_map(|part| match part {
            CostPart::Chosen(_, chosen) | CostPart::Materials(chosen) => Some(chosen.measure),
            CostPart::Choose(_) => Some(Measure::Count(1)),
            CostPart::OneOf(_) => self.crew_alternative().map(|(n, _)| Measure::TotalPower(n)),
            CostPart::This(_)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::ManaForEach(..)
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::ExileTopOfGraveyard { .. }
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::StickerKicker
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::RollDie(_)
            | CostPart::SpendOnlyOnXColors(_)
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::OpponentGainsLife(_)
            | CostPart::EachOtherPlayerGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::ManaCostOf(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. } => None,
        })
    }
}
