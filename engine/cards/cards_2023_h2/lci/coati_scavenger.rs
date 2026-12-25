// Generated from the card store by `just card header`: notes go below the end marker.
//! Coati Scavenger {2}{G}
//! Creature — Raccoon, 3/2
//!
//! Descend 4 — When this creature enters, if there are four or more permanent cards in your
//! graveyard, return target permanent card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 63b469017252, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoatiScavenger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            )),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .flavor_words(&[FlavorWord::new(0, "Descend 4")])
    .card();
