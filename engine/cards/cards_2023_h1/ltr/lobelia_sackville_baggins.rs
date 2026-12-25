// Generated from the card store by `just card header`: notes go below the end marker.
//! Lobelia Sackville-Baggins {2}{B}
//! Legendary Creature — Halfling Citizen, 2/3
//!
//! Flash
//! Menace
//! When Lobelia enters, exile target creature card from an opponent's graveyard that was put there
//! from the battlefield this turn, then create X Treasure tokens, where X is the exiled card's
//! power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::LobeliaSackvilleBaggins
    .keywords(Keywords::FLASH.union(Keywords::MENACE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
            Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            },
        ])))
        .effect(&sequence(&[
            exile(target()),
            create_tokens_arriving(you(), &TREASURE, Amount::Power(target()), Arrival::NONE),
        ]))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LOBELIA: &str = Card::LobeliaSackvilleBaggins;

    pub const SCENARIOS: &[Scenario] = &[
        // Its ruling: X is the card's power as it last existed in the graveyard. Boneyard Wurm
        // counts itself there, and no longer does once it is exiled.
        Scenario::new("Lobelia counts the exiled card's power as it was in the graveyard")
            .interaction(&[Card::BoneyardWurm, Card::FatalPush])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[LOBELIA, Card::FatalPush])
            .battlefield(P1, &[Card::BoneyardWurm])
            .graveyard(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::FatalPush),
                Resolve,
                ME.casts(LOBELIA),
                Resolve,
                Resolve,
                THEM.has(Zone::Exile, Card::BoneyardWurm, 1),
                ME.controls(crate::tokens::TREASURE_TOKEN, 2),
            ]),
    ];
}
