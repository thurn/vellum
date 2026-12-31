// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun's Bounty {1}{W}
//! Instant
//!
//! You gain 4 life.
//! Recover {1}{W} (When a creature is put into your graveyard from the battlefield, you may pay
//! {1}{W}. If you do, return this card from your graveyard to your hand. Otherwise, exile this
//! card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunsBounty
    .abilities(&[
        Ability::spell().effect(&gain_life(you(), 4)),
        Ability::recover(Cost::mana(mana("{1}{W}"))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Sun's Bounty is exiled when its recover cost is not paid after Lightning Bolt",
    )
    .interaction(&[Card::LightningBolt])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::SilvercoatLion,
        ],
    )
    .hand(P0, &[Card::SunsBounty])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Mountain])
    .hand(P1, &[Card::LightningBolt])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::cast(P0, Card::SunsBounty),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::pass(P1),
        Action::cast(P1, Card::LightningBolt),
        Action::choose(P1, DecisionKind::Target, Card::SilvercoatLion),
        Action::answer(P0, DecisionKind::YesNo, Pick::No),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Tapped {
            player: P0,
            card: Card::Plains,
            count: 2,
        }),
        Action::assert(Assertion::Tapped {
            player: P1,
            card: Card::Plains,
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::LightningBolt),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Exile,
            card: Some(Card::SunsBounty),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Exile,
            card: Some(Card::SunsBounty),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::SilvercoatLion),
            count: 1,
        }),
        Action::assert(Assertion::Life {
            player: P0,
            life: 24,
        }),
    ])];
}
