// Generated from the card store by `just card header`: notes go below the end marker.
//! Myojin of Night's Reach {5}{B}{B}{B}
//! Legendary Creature — Spirit, 5/2
//!
//! Myojin of Night's Reach enters with a divinity counter on it if you cast it from your hand.
//! Myojin of Night's Reach has indestructible as long as it has a divinity counter on it.
//! Remove a divinity counter from Myojin of Night's Reach: Each opponent discards their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST_FROM_YOUR_HAND: Condition = Condition::CastFrom(Objects::This, Zone::Hand);

pub static CARD: CardDef = Printed::MyojinOfNightsReach
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Divinity,
            &Amount::Fixed(1),
        ))
        .only_if(&CAST_FROM_YOUR_HAND),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Divinity),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::activated(Cost::part(&CostPart::This(CostAction::RemoveCounter(
            Some(CounterKind::Divinity),
        ))))
        .effect(&Effect::DiscardCards(hand_of(&Players::EachOpponent))),
    ])
    .card();
