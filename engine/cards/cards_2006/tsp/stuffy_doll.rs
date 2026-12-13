// Generated from the card store by `just card header`: notes go below the end marker.
//! Stuffy Doll {5}
//! Artifact Creature — Construct, 0/1
//!
//! Indestructible
//! As this creature enters, choose a player.
//! Whenever this creature is dealt damage, it deals that much damage to the chosen player.
//! {T}: This creature deals 1 damage to itself.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StuffyDoll
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Player)),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::DealDamage {
            to: Recipients::Players(Players::Chosen),
            amount: Amount::Carried,
        }),
        Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::This),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOLL: &str = Card::StuffyDoll;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: a creature can be dealt more damage than its toughness, and the trigger
        // deals all of it, 3 and not 1, to the chosen player.
        Scenario::new("Lightning Bolt on Stuffy Doll deals 3 damage to the chosen player")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[DOLL, Card::LightningBolt])
            .actions(&[
                ME.casts(DOLL),
                Resolve,
                ME.chooses_player(THEM),
                ME.casts(Card::LightningBolt),
                ME.targets(DOLL),
                Resolve,
                Resolve,
                THEM.life(17),
                ME.has(Zone::Battlefield, DOLL, 1),
            ]),
        // Only damage dealt to Stuffy Doll itself triggers it.
        Scenario::new("Lightning Bolt on another creature does not trigger Stuffy Doll")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[DOLL, Card::LightningBolt])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(DOLL),
                Resolve,
                ME.chooses_player(THEM),
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                stack(0),
                THEM.life(20),
                ME.life(20),
            ]),
    ];
}
