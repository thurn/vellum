// Generated from the card store by `just card header`: notes go below the end marker.
//! Mighty Servant of Leuk-o {3}
//! Artifact — Vehicle, 6/6
//!
//! Trample
//! Ward—Discard a card.
//! Whenever this Vehicle becomes crewed for the first time each turn, if it was crewed by exactly
//! two creatures, it gains "Whenever this creature deals combat damage to a player, draw two cards"
//! until end of turn.
//! Crew 4
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It was crewed by exactly two creatures", of the crew ability that made it crewed.
const BY_TWO: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::CrewPaymentCount),
    Comparison::Equal,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::MightyServantOfLeukO
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::triggered(&Trigger::BECOMES_CREWED)
            .first_time_each_turn()
            .only_if(&BY_TWO)
            .effect(&modify(
                this(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
        Ability::crew(4),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 2)),
    ])
    .card();
