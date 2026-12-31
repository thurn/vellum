// Generated from the card store by `just card header`: notes go below the end marker.
//! Forethought Amulet {5}
//! Artifact
//!
//! At the beginning of your upkeep, sacrifice this artifact unless you pay {3}.
//! If an instant or sorcery source would deal 3 or more damage to you, it deals 2 damage to you
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ForethoughtAmulet
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{3}"))),
            Ability::replacing(&Replacement::limits_damage_to(
                &DamageMatch {
                    source: Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    to: Some(Recipients::Players(Players::You)),
                    combat: None,
                },
                2,
            )),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AMULET: &str = Card::ForethoughtAmulet;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A Bolt deals 2 and a Shock is unchanged")
            .interaction(&[Card::LightningBolt, Card::Shock])
            .battlefield(P0, &[AMULET])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P1, &[Card::LightningBolt, Card::Shock])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                Resolve,
                ME.life(18),
                ME.passes(),
                THEM.casts(Card::Shock),
                THEM.targets_player(ME),
                ME.life(16),
            ]),
        Scenario::new("Damage to the opponent is unchanged")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[AMULET, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("It is sacrificed in its controller's upkeep when {3} isn't paid")
            .battlefield(P0, &[AMULET])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.controls(AMULET, 0),
            ]),
    ];
}
