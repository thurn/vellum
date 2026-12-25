// Generated from the card store by `just card header`: notes go below the end marker.
//! Super Mutant Scavenger {4}{G}
//! Creature — Mutant Warrior, 5/5
//!
//! Trample
//! When this creature enters or dies, return up to one target Aura or Equipment card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 4dbda0c9443c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = return_to_hand(target());

pub static CARD: CardDef = Printed::SuperMutantScavenger
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Subtype(Subtype::Aura), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Subtype(Subtype::Aura), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
