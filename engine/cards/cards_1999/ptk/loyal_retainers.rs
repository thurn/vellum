// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Retainers {2}{W}
//! Creature — Human Advisor, 1/1
//!
//! Sacrifice this creature: Return target legendary creature card from your graveyard to the
//! battlefield. Activate only during your turn, before attackers are declared.
// End of the generated card header.
// Provisional (unread fcebab9e6fd9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalRetainers
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
