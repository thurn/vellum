// Generated from the card store by `just card header`: notes go below the end marker.
//! Toggo, Goblin Weaponsmith {2}{R}
//! Legendary Creature — Goblin Artificer, 2/2
//!
//! Landfall — Whenever a land you control enters, create a colorless Equipment artifact token named
//! Rock with "Equipped creature has '{1}, {T}, Sacrifice Rock: This creature deals 2 damage to any
//! target'" and equip {1}.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ROCK: CardDef = Token::Rock
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::TAP, CostPart::sacrifice_granter()],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();

static LAND_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef = Printed::ToggoGoblinWeaponsmith
    .abilities(&[
        Ability::triggered(&LAND_ENTERS)
            .landfall()
            .effect(&create_tokens(you(), &ROCK, 1)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card()
    .creating(&[&ROCK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
