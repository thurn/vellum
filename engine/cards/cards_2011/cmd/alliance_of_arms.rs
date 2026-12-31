// Generated from the card store by `just card header`: notes go below the end marker.
//! Alliance of Arms {W}
//! Sorcery
//!
//! Join forces — Starting with you, each player may pay any amount of mana. Each player creates X
//! 1/1 white Soldier creature tokens, where X is the total amount of mana paid this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Alliance of Arms
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::AllianceOfArms
    .abilities(&[
        Ability::spell().effect(&Effect::join_mana(&create_tokens_arriving(
            each_player(),
            &SOLDIER,
            Amount::ThatMany,
            Arrival::NONE,
        ))),
    ])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each player gets as many Soldiers as all players paid together")
            .battlefield(P0, &[Card::Plains; 3])
            // A land in hand holds priority after the spell, before anyone untaps.
            .hand(P0, &[Card::AllianceOfArms, Card::Wastes])
            .battlefield(P1, &[Card::Forest; 2])
            .actions(&[
                ME.casts(Card::AllianceOfArms),
                Resolve,
                ME.chooses_number(2),
                THEM.chooses_number(1),
                ME.controls("Soldier Token", 3),
                THEM.controls("Soldier Token", 3),
                ME.tapped(Card::Plains, 3),
                THEM.tapped(Card::Forest, 1),
            ]),
        Scenario::new("Nobody pays and no Soldier is created")
            .battlefield(P0, &[Card::Plains])
            // A land in hand holds priority after the spell, before anyone untaps.
            .hand(P0, &[Card::AllianceOfArms, Card::Wastes])
            .battlefield(P1, &[Card::Forest; 2])
            .actions(&[
                ME.casts(Card::AllianceOfArms),
                Resolve,
                // The caster has no mana left, so only the opponent is asked.
                THEM.chooses_number(0),
                ME.controls("Soldier Token", 0),
                THEM.controls("Soldier Token", 0),
            ]),
        Scenario::new("Both players together pay more than ten")
            .battlefield(P0, &[Card::Plains; 8])
            // A land in hand holds priority after the spell, before anyone untaps.
            .hand(P0, &[Card::AllianceOfArms, Card::Wastes])
            .battlefield(P1, &[Card::Forest; 5])
            .actions(&[
                ME.casts(Card::AllianceOfArms),
                Resolve,
                ME.chooses_number(7),
                THEM.chooses_number(5),
                ME.controls("Soldier Token", 12),
                THEM.controls("Soldier Token", 12),
            ]),
        Scenario::new("Two of four players pay and all four get the total")
            .seats(4)
            .battlefield(P0, &[Card::Plains])
            // A land in hand holds priority after the spell, before anyone untaps.
            .hand(P0, &[Card::AllianceOfArms, Card::Wastes])
            .battlefield(P2, &[Card::Island; 2])
            .battlefield(P3, &[Card::Swamp; 1])
            .actions(&[
                ME.casts(Card::AllianceOfArms),
                Resolve,
                Player(P2).chooses_number(2),
                Player(P3).chooses_number(1),
                ME.controls("Soldier Token", 3),
                THEM.controls("Soldier Token", 3),
                Player(P2).controls("Soldier Token", 3),
                Player(P3).controls("Soldier Token", 3),
            ]),
    ];
}
