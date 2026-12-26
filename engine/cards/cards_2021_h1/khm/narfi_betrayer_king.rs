// Generated from the card store by `just card header`: notes go below the end marker.
//! Narfi, Betrayer King {3}{U}{B}
//! Legendary Snow Creature — Zombie Wizard, 4/3
//!
//! Other snow and Zombie creatures you control get +1/+1.
//! {S}{S}{S}: Return this card from your graveyard to the battlefield tapped. ({S} can be paid with
//! one mana from a snow source.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NarfiBetrayerKing
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::AnyOf(&[
                Filter::All(&[creature(), yours(), Filter::Supertypes(Supertypes::SNOW)]),
                Filter::All(&[creature(), yours(), Filter::Subtype(Subtype::Zombie)]),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{S}{S}{S}")))
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
