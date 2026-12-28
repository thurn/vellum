// Generated from the card store by `just card header`: notes go below the end marker.
//! Oathkeeper, Takeno's Daisho {3}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +3/+1.
//! Whenever equipped creature dies, return that card to the battlefield under your control if it's
//! a Samurai card.
//! When Oathkeeper is put into a graveyard from the battlefield, exile equipped creature.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::OathkeeperTakenosDaisho
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 1)],
        }),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Dies, Subject::AttachedTo) }).effect(
            &if_then(
                Condition::Is(
                    Objects::TriggeredOnIn(Zone::Graveyard),
                    Filter::Subtype(Subtype::Samurai),
                ),
                &put_onto_battlefield(&onto_battlefield_under(that_card(), you())),
            ),
        ),
        Ability::triggered(&Trigger::DIES).effect(&exile(Objects::AttachedTo)),
        Ability::equip(mana("{2}")),
    ])
    .card();
