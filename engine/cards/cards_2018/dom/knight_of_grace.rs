// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Grace {1}{W}
//! Creature — Human Knight, 2/2
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Hexproof from black (This creature can't be the target of black spells or abilities your
//! opponents control.)
//! This creature gets +1/+0 as long as any player controls a black permanent.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfGrace
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HEXPROOF_FROM_BLACK))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(exists(&permanents(Filter::Colors(Colors::BLACK)))),
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Knight of Grace gets +1/+0 from an opponent's black Royal Assassin")
                .interaction(&[Card::RoyalAssassin])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::KnightOfGrace])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::RoyalAssassin])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::KnightOfGrace,
                        token: false,
                        power: 3,
                        toughness: 2,
                    }),
                ]),
        ];
}
