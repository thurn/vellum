// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaya, Venerated Firemage {4}{R}
//! Legendary Planeswalker — Jaya, loyalty 5
//!
//! If another red source you control would deal damage to a permanent or player, it deals that much
//! damage plus 1 to that permanent or player instead.
//! −2: Jaya deals 2 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JayaVeneratedFiremage
    .abilities(&[
        Ability::replacing(&damage_plus(
            &DamageMatch {
                source: Filter::All(&[
                    Filter::Colors(Colors::RED),
                    yours(),
                    Filter::Not(&Filter::OneOf(&Objects::This)),
                ]),
                to: None,
                combat: None,
            },
            1,
        )),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JAYA: &str = Card::JayaVeneratedFiremage;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // Another red source of yours deals one more; Jaya's own ability does not.
        Scenario::new("Jaya adds 1 to Lightning Bolt but not to their own damage")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain, JAYA])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.activates(JAYA, 1),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(14),
            ]),
        // An opponent's red source is not yours.
        Scenario::new("Jaya adds nothing to an opponent's Lightning Bolt")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[JAYA])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
            ]),
    ];
}
