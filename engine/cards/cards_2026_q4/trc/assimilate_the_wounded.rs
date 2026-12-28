// Generated from the card store by `just card header`: notes go below the end marker.
//! Assimilate the Wounded {2}{B}
//! Instant
//!
//! For each opponent, assimilate up to one target creature card from that player's graveyard that
//! was put there from the battlefield this turn. (Put it onto the battlefield under your control
//! with a +1/+1 counter. It's a Borg artifact creature and loses all other creature types.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssimilateTheWounded
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Owned(&Players::EachOpponent),
                    Filter::PutIntoGraveyardThisTurn {
                        from: Some(Zone::Battlefield),
                    },
                ]),
            )
            .for_each_opponent(),
        )
        .effect(&assimilate(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WOUNDED: &str = Card::AssimilateTheWounded;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Only the creature that died this turn is assimilated")
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .hand(P0, &[Card::Murder, WOUNDED])
                .battlefield(P1, &[BEARS])
                .graveyard(P1, &[Card::HillGiant])
                .interaction(&[Card::Murder])
                .actions(&[
                    ME.casts(Card::Murder),
                    Resolve,
                    ME.casts(WOUNDED),
                    ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    Resolve,
                    THEM.has(Zone::Battlefield, BEARS, 1),
                    THEM.has(Zone::Graveyard, Card::HillGiant, 1),
                ]),
        ];
}
