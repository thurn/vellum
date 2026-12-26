// Generated from the card store by `just card header`: notes go below the end marker.
//! Groom's Finery {1}{B}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0. It gets an additional +0/+2 and has deathtouch as long as an
//! Equipment named Bride's Gown is attached to a creature you control.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// An Equipment named Bride's Gown on a creature you control.
const PARTNER_ATTACHED: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::EquippedWith(&Filter::Named("Bride's Gown")),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::GroomsFinery
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(PARTNER_ATTACHED),
            modifications: &[
                Modification::ModifyPt(0, 2),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
