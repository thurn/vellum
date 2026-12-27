// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodhall Priest {2}{B}{R}
//! Creature — Vampire Cleric, 4/4
//!
//! Whenever this creature enters or attacks, if you have no cards in hand, this creature deals 2
//! damage to any target.
//! Madness {1}{B}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NO_CARDS_IN_HAND: Condition = Condition::Compare(
    Amount::Count(&hand_of(&Players::You)),
    Comparison::Equal,
    Amount::Fixed(0),
);
static DEAL_TWO: Effect = Effect::DealDamage {
    to: Recipients::target(vellum_card::SpecIx::new(0)),
    amount: Amount::Fixed(2),
};

pub static CARD: CardDef = Printed::BloodhallPriest
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&NO_CARDS_IN_HAND)
            .target(&TargetSpec::any_target())
            .effect(&DEAL_TWO),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&NO_CARDS_IN_HAND)
            .target(&TargetSpec::any_target())
            .effect(&DEAL_TWO)
            .in_paragraph_before(),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{B}{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
