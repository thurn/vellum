// Generated from the card store by `just card header`: notes go below the end marker.
//! Steam Vines {1}{R}{R}
//! Enchantment — Aura
//!
//! Enchant land
//! When enchanted land becomes tapped, destroy it and this Aura deals 1 damage to that land's
//! controller. That player attaches this Aura to a land of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SteamVines
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::triggered(&Trigger::becomes_tapped(Subject::AttachedTo)).effect(&sequence(&[
            destroy(Objects::TriggeredOn),
            deal_damage_to(controller_of(Objects::TriggeredOn), 1),
            // An Aura that has left moves nowhere, so nobody is asked.
            if_then(
                exists(&this()),
                &sequence(&[
                    choose(
                        controller_of(Objects::TriggeredOn),
                        permanents(Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::EnchantableByAll(&Objects::This),
                        ])),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    attach(this(), those()),
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the tapped land's controller takes the damage and moves the Aura")
                .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
                .battlefield(P1, &[Card::Forest, Card::Island])
                .hand(P0, &[Card::SteamVines])
                .hand(P1, &[Prop::GreenCreature])
                .library(P1, &[Card::Swamp])
                .actions(&[
                    ME.casts(Card::SteamVines),
                    ME.targets(Card::Forest),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Prop::GreenCreature),
                    Resolve,
                    THEM.picks(Card::Island),
                    THEM.has(Zone::Graveyard, Card::Forest, 1),
                    ME.controls(Card::SteamVines, 1),
                ]),
        ];
}
