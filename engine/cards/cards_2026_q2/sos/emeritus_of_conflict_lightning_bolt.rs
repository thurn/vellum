// Generated from the card store by `just card header`: notes go below the end marker.
//! Emeritus of Conflict {1}{R}
//! Creature — Human Wizard, 2/2
//!
//! First strike
//! Whenever you cast your third spell each turn, this creature becomes prepared. (While it's
//! prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Lightning Bolt {R}
//! Instant
//!
//! Lightning Bolt deals 3 damage to any target.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::EmeritusOfConflictLightningBolt,
    PrintedShape::EmeritusOfConflict,
    &[
        Printed::EmeritusOfConflict
            .keywords(Keywords::FIRST_STRIKE)
            .abilities(&[Ability::triggered(
                &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(3)),
            )
            .effect(&PREPARE)]),
        Printed::LightningBolt.abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Emeritus of Conflict is prepared by the third spell")
                .interaction(&[Card::Shock])
                .battlefield(
                    P0,
                    &[
                        Card::EmeritusOfConflictLightningBolt,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::Shock; 3])
                .actions(&[
                    ME.casts(Card::Shock),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.casts(Card::Shock),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.has(Zone::Exile, "Lightning Bolt", 0),
                    ME.casts(Card::Shock),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.has(Zone::Exile, "Lightning Bolt", 1),
                ]),
        ];
}
