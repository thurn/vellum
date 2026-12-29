// Generated from the card store by `just card header`: notes go below the end marker.
//! Ekthi, Contaminator Priest {3}{W}
//! Legendary Creature — Phyrexian Cleric, 3/3
//!
//! Other Phyrexians you control get +1/+1.
//! Each Equipment you control has living weapon. (Whenever an Equipment you control enters, create
//! a 0/0 black Phyrexian Germ creature token, then attach that Equipment to it.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EkthiContaminatorPriest
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Phyrexian),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[crate::tokens::living_weapon()])
    .card()
    .creating(&[&crate::tokens::PHYREXIAN_GERM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
