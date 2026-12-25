// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Deliverance {6}{W}{W}
//! Creature — Angel, 6/6
//!
//! Flying
//! Delirium — Whenever this creature deals damage, if there are four or more card types among cards
//! in your graveyard, exile target creature an opponent controls.
// End of the generated card header.
// Provisional (unread 7a65076bd073, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfDeliverance
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE)
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&exile(target()))])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
