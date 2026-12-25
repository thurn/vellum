// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaper of Flight Moonsilver {3}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! Delirium — Sacrifice another creature: This creature gets +2/+1 until end of turn. Activate only
//! if there are four or more card types among cards in your graveyard.
// End of the generated card header.
// Provisional (unread b1db944186fd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReaperOfFlightMoonsilver
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
