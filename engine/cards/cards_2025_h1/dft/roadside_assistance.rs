// Generated from the card store by `just card header`: notes go below the end marker.
//! Roadside Assistance {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature or Vehicle
//! When this Aura enters, create a 1/1 colorless Pilot creature token with "This token saddles
//! Mounts and crews Vehicles as though its power were 2 greater."
//! Enchanted permanent gets +1/+1 and has lifelink.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::PILOT;

pub static CARD: CardDef = Printed::RoadsideAssistance
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            creature(),
            Filter::Subtype(Subtype::Vehicle),
        ]))),
        when_enters(&create_tokens(you(), &PILOT, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
    ])
    .card()
    .creating(&[&PILOT]);
