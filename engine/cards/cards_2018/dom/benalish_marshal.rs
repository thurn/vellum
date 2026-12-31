// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Marshal {W}{W}{W}
//! Creature — Human Knight, 3/3
//!
//! Other creatures you control get +1/+1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishMarshal
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Benalish Marshal pumps your creatures and not an opponent's Wood Elves")
                .interaction(&[Card::WoodElves])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::BenalishMarshal, Card::GrizzlyBears])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::WoodElves])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::BenalishMarshal,
                        token: false,
                        power: 3,
                        toughness: 3,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::GrizzlyBears,
                        token: false,
                        power: 3,
                        toughness: 3,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: Card::WoodElves,
                        token: false,
                        power: 1,
                        toughness: 1,
                    }),
                ]),
        ];
}
