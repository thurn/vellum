// Generated from the card store by `just card header`: notes go below the end marker.
//! Mikaeus, the Unhallowed {3}{B}{B}{B}
//! Legendary Creature — Zombie Cleric, 5/5
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! Whenever a Human deals damage to you, destroy it.
//! Other non-Human creatures you control get +1/+1 and have undying. (When a creature with undying
//! dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control
//! with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::MikaeusTheUnhallowed
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(Filter::Subtype(Subtype::Human)),
            Players::You,
            false,
        ))
        .effect(&destroy(that_card())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::undying()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Silvercoat Lion killed beside Mikaeus returns through the undying he grants",
    )
    .interaction(&[Card::LightningBolt, Card::SilvercoatLion])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            Card::Mountain,
            Card::MikaeusTheUnhallowed,
            Card::SilvercoatLion,
        ],
    )
    .hand(P0, &[Card::LightningBolt])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::LightningBolt),
        Action::choose(P0, DecisionKind::Target, Card::SilvercoatLion),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::SilvercoatLion,
            kind: CounterKind::PlusOne,
            count: 1,
        }),
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::SilvercoatLion,
            token: false,
            power: 4,
            toughness: 4,
        }),
    ])];
}
