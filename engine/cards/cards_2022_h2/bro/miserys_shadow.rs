// Generated from the card store by `just card header`: notes go below the end marker.
//! Misery's Shadow {1}{B}
//! Creature — Shade, 2/2
//!
//! If a creature an opponent controls would die, exile it instead.
//! {1}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread bb7824e2917d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MiserysShadow
    .abilities(&[
        Ability::replacing(&Replacement::put_into(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::InZone(Zone::Battlefield),
            ]),
            Zone::Graveyard,
            Zone::Exile,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A creature dying to Doom Blade is exiled by another creature's replacement",
    )
    .interaction(&[Card::DoomBlade, Card::GiantSpider])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::MiserysShadow, Card::Swamp, Card::Swamp])
    .hand(P0, &[Card::DoomBlade])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::GiantSpider])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::DoomBlade),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::GiantSpider),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Exile,
            card: Some(Card::GiantSpider),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Exile,
            card: Some(Card::GiantSpider),
            count: 1,
        }),
    ])];
}
