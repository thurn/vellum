// Generated from the card store by `just card header`: notes go below the end marker.
//! Slave of Bolas {3}{U/R}{B}
//! Sorcery
//!
//! Gain control of target creature. Untap that creature. It gains haste until end of turn.
//! Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlaveOfBolas
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::Indefinite),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLAVE: &str = Card::SlaveOfBolas;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A creature another player controls at the next end step is never sacrificed",
    )
    .battlefield(
        P0,
        &[
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Island,
        ],
    )
    .hand(P0, &[SLAVE])
    .battlefield(
        P1,
        &[
            Prop::GreenCreature,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .hand(P1, &[Card::TurnAgainst])
    .library(P0, &[Card::Island, Card::Island])
    .library(P1, &[Card::Island, Card::Island])
    .interaction(&[Card::TurnAgainst])
    .actions(&[
        ME.casts(SLAVE),
        Resolve,
        ME.controls(Prop::GreenCreature, 1),
        ME.passes(),
        THEM.casts(Card::TurnAgainst),
        THEM.has(Zone::Graveyard, Card::TurnAgainst, 1),
        advance_to(3, TurnStep::Upkeep),
        ME.controls(Prop::GreenCreature, 1),
    ])];
}
