// Generated from the card store by `just card header`: notes go below the end marker.
//! Komainu Battle Armor {2}{R}
//! Artifact Creature — Equipment Dog, 2/2
//!
//! Menace
//! Equipped creature gets +2/+2 and has menace.
//! Whenever this creature or equipped creature deals combat damage to a player, goad each creature
//! that player controls.
//! Reconfigure {4} ({4}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "This creature or equipped creature deals combat damage to a player".
static EQUIPPED_HITS: Trigger =
    Trigger::deals_damage(Subject::AttachedTo, Dealing::Combat, DealtTo::Player);
static HITS: Trigger = Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.also(&EQUIPPED_HITS);

pub static CARD: CardDef = Printed::KomainuBattleArmor
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::triggered(&HITS).effect(&goad(permanents_controlled_by(
            &Players::ThatPlayer,
            Filter::Types(Types::CREATURE),
        ))),
        Ability::reconfigure_attach(mana("{4}")),
        Ability::reconfigure_unattach(mana("{4}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
