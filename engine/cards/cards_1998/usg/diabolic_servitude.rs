// Generated from the card store by `just card header`: notes go below the end marker.
//! Diabolic Servitude {3}{B}
//! Enchantment
//!
//! When this enchantment enters, return target creature card from your graveyard to the
//! battlefield.
//! When the creature put onto the battlefield with this enchantment dies, exile it and return this
//! enchantment to its owner's hand.
//! When this enchantment leaves the battlefield, exile the creature put onto the battlefield with
//! this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ITS_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::OneOf(&Objects::PutOntoBattlefieldWithThis)),
);

pub static CARD: CardDef = Printed::DiabolicServitude
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                linked: true,
                ..onto_battlefield(target())
            })),
        Ability::triggered(&ITS_CREATURE_DIES).effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            return_to_hand(this()),
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&exile(Objects::PutOntoBattlefieldWithThis)),
    ])
    .card();
