// Generated from the card store by `just card header`: notes go below the end marker.
//! Zur's Weirding {3}{U}
//! Enchantment
//!
//! Players play with their hands revealed.
//! If a player would draw a card, they reveal it instead. Then any other player may pay 2 life. If
//! a player does, put that card into its owner's graveyard. Otherwise, that player draws a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZursWeirding
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::HAND_REVEALED),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::draws(Players::EachPlayer)).effect(&sequence(&[
            reveal(top_of_library(&Players::ThatPlayer, 1)),
            Effect::FirstToPay {
                players: Players::EachOther(&Players::ThatPlayer),
                cost: Cost::part(&CostPart::Life(2)),
                paid: &Effect::PutIntoGraveyard(those()),
                unpaid: &draw(that_player(), 1),
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZUR: &str = Card::ZursWeirding;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const DRAW_TWO: &str = Card::Divination;
    const UPKEEP: Action = advance_to(2, TurnStep::Upkeep);
    const UPKEEP_OVER: Action = advance_to(2, TurnStep::PrecombatMain);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Another player pays 2 life to put the revealed card into the graveyard")
            .battlefield(P0, &[ZUR])
            .library(P1, &[BEARS])
            .actions(&[
                UPKEEP,
                THEM.passes(),
                ME.yes(),
                ME.life(18),
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.has(Zone::Hand, BEARS, 0),
            ]),
        Scenario::new("The revealed card is drawn when nobody pays")
            .battlefield(P0, &[ZUR])
            .library(P1, &[BEARS])
            .actions(&[
                UPKEEP,
                THEM.passes(),
                ME.no(),
                ME.life(20),
                THEM.has(Zone::Hand, BEARS, 1),
            ]),
        Scenario::new("A player who can't pay 2 life is not asked")
            .life(P0, 1)
            .battlefield(P0, &[ZUR])
            .library(P1, &[BEARS])
            .actions(&[UPKEEP_OVER, ME.life(1), THEM.has(Zone::Hand, BEARS, 1)]),
        Scenario::new("Each of two Zur's Weirdings replaces a draw once")
            .battlefield(P0, &[ZUR, ZUR])
            .library(P1, &[BEARS])
            .actions(&[
                UPKEEP,
                THEM.passes(),
                ME.no(),
                ME.no(),
                THEM.has(Zone::Hand, BEARS, 1),
            ]),
        Scenario::new("Each card of a draw of two is revealed and offered on its own")
            .interaction(&[DRAW_TWO])
            .battlefield(P0, &[ZUR, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[DRAW_TWO])
            .library(P0, &[BEARS, GIANT])
            .actions(&[
                ME.casts(DRAW_TWO),
                Resolve,
                THEM.yes(),
                THEM.no(),
                THEM.life(18),
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Hand, GIANT, 1),
            ]),
    ];
}
