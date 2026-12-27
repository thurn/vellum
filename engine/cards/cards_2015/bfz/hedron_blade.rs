// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedron Blade {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Whenever equipped creature becomes blocked by one or more colorless creatures, it gains
//! deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy
//! it.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COLORLESS_BLOCKERS: Trigger = Trigger::becomes_blocked_by_one_or_more(
    vellum_card::Subject::AttachedTo,
    &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colorless]),
);

pub static CARD: CardDef = Printed::HedronBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&COLORLESS_BLOCKERS).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
