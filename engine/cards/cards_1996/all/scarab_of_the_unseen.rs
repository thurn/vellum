// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarab of the Unseen {2}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Return all Auras attached to target permanent you own to their
//! owners' hands. Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarabOfTheUnseen
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(Filter::Owned(&Players::You)))
            .effect(&sequence(&[
                return_to_hand(permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&target()),
                ]))),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
