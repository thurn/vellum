// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Reins {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. Until end of turn, it
//! gains haste and "Whenever this creature deals combat damage to a player or battle, create a
//! Treasure token." (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::FurnaceReins
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_BATTLE)
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
