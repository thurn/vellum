// Generated from the card store by `just card header`: notes go below the end marker.
//! The Dominion Bracelet {2}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has "{15}, Exile The Dominion Bracelet: You control target
//! opponent during their next turn. This ability costs {X} less to activate, where X is this
//! creature's power. Activate only as a sorcery." (You see all cards that player could see and make
//! all decisions for them.)
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Where X is this creature's power": the creature the ability is granted to.
static ITS_POWER: Amount = Amount::Power(Objects::This);

pub static CARD: CardDef = Printed::TheDominionBracelet
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::activated(Cost::of(
        ManaCost::generic(15),
        &[CostPart::exile_granter()],
    ))
    .costs_less_by(&ITS_POWER)
    .as_a_sorcery()
    .target(&TargetSpec::opponent())
    .effect(&control_player(target_player()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
