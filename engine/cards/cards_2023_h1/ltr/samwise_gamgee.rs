// Generated from the card store by `just card header`: notes go below the end marker.
//! Samwise Gamgee {G}{W}
//! Legendary Creature — Halfling Peasant, 2/2
//!
//! Whenever another nontoken creature you control enters, create a Food token. (It's an artifact
//! with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! Sacrifice three Foods: Return target historic card from your graveyard to your hand. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 4f6e935201a1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SamwiseGamgee
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Food),
            3,
        )]))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Whose(&Players::You), Filter::Historic]),
        ))
        .effect(&return_to_hand(target())),
    ])
    .card()
    .creating(&[&FOOD]);
