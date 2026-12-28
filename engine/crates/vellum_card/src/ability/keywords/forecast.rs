//! Forecast, an activated ability of a card in its owner's hand that reveals it
//! ([CR 702.57a]).
//!
//! [CR 702.57a]: https://yawgatog.com/resources/magic-rules/#R70257a

use crate::Ability;
use crate::ability::Timing;
use crate::cost::{Cost, CostAction, CostPart};
use crate::effect::Effect;
use crate::mana::ManaCost;
use crate::target::TargetSpec;

/// Forecast's cost after its mana: "Reveal this card from your hand".
static REVEAL_THIS: [CostPart; 1] = [CostPart::This(CostAction::Reveal)];

impl Ability {
    /// Forecast — [cost] ([CR 702.57a]): "A forecast ability is an activated ability that can
    /// be activated only from a player’s hand." It is activated only during the upkeep step of
    /// the card's owner and only once each turn ([CR 702.57b]): "The controller of the
    /// forecast ability reveals the card with that ability from their hand as the ability is
    /// activated." `target` and `effect` are
    /// the written ability's: Piercing Rays' "Tap target untapped creature."
    ///
    /// [CR 702.57a]: https://yawgatog.com/resources/magic-rules/#R70257a
    /// [CR 702.57b]: https://yawgatog.com/resources/magic-rules/#R70257b
    pub const fn forecast(
        mana: ManaCost,
        target: &'static TargetSpec,
        effect: &'static Effect,
    ) -> Ability {
        Ability::activated(Cost::of(mana, &REVEAL_THIS))
            .in_hand()
            .once_each_turn()
            .during_your_upkeep()
            .target(target)
            .effect(effect)
    }

    /// Forecast whose cost has no mana and taps permanents before revealing the card, as Sky
    /// Hussar's "Forecast — Tap two untapped white and/or blue creatures you control, Reveal
    /// this card from your hand". `parts` are the tap and then the reveal of this card. The
    /// tapped creatures may have summoning sickness, since the cost has no {T} (see CR 302.6).
    ///
    /// # Panics
    ///
    /// As the definition compiles, if `parts` are anything else.
    pub const fn forecast_tapping(parts: &'static [CostPart], effect: &'static Effect) -> Ability {
        assert!(
            matches!(
                parts,
                [
                    CostPart::Chosen(CostAction::Tap, _),
                    CostPart::This(CostAction::Reveal)
                ]
            ),
            "forecast's cost taps permanents and then reveals the card"
        );
        Ability::activated(Cost::of_parts(parts))
            .in_hand()
            .once_each_turn()
            .during_your_upkeep()
            .effect(effect)
    }

    /// Whether this is a forecast ability ([`Ability::forecast`]).
    pub fn is_forecast(&self) -> bool {
        matches!(self.timing(), Timing::YourUpkeep)
            && matches!(
                self.cost().parts(),
                [CostPart::This(CostAction::Reveal)]
                    | [
                        CostPart::Chosen(CostAction::Tap, _),
                        CostPart::This(CostAction::Reveal)
                    ]
            )
    }
}
