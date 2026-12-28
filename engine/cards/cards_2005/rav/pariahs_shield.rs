// Generated from the card store by `just card header`: notes go below the end marker.
//! Pariah's Shield {5}
//! Artifact — Equipment
//!
//! All damage that would be dealt to you is dealt to equipped creature instead.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PariahsShield
    .abilities(&[
        Ability::replacing(&Replacement::redirects_damage(
            Players::You,
            Objects::AttachedTo,
        )),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIELD: &str = Card::PariahsShield;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Unattached Pariah's Shield leaves damage to you as it is")
                .interaction(&[BOLT])
                .battlefield(P0, &[SHIELD, Card::Mountain])
                .hand(P0, &[BOLT])
                .actions(&[ME.casts(BOLT), ME.targets_player(ME), Resolve, ME.life(17)]),
        ];
}
