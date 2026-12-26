// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoke Shroud {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has flying.
//! When a Ninja you control enters, you may return this card from your graveyard to the battlefield
//! attached to that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const THAT_NINJA: Filter = Filter::OneOf(&Objects::TriggeredOn);
const NINJA: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Ninja),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::SmokeShroud
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Enters, Subject::A(NINJA)))
            .in_graveyard()
            .effect(&may(
                you(),
                &put_onto_attached(&onto_battlefield(this()), &THAT_NINJA),
            )),
    ])
    .card();
