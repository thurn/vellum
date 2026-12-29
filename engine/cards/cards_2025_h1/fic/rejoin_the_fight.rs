// Generated from the card store by `just card header`: notes go below the end marker.
//! Rejoin the Fight {5}{B}
//! Sorcery
//!
//! Mill three cards. Then starting with the next opponent in turn order, each opponent chooses a
//! creature card in your graveyard that hasn't been chosen. Return each card chosen this way to the
//! battlefield under your control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_CARD: Filter = Filter::Types(Types::CREATURE);

pub static CARD: CardDef = Printed::RejoinTheFight
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(you(), 3),
        Effect::Choice(ChoiceEffect::DistinctByOpponents(&CREATURE_CARD)),
        put_onto_battlefield(&onto_battlefield_under(those(), you())),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each opponent picks a distinct creature card from your graveyard")
                .seats(3)
                .battlefield(P0, &[Card::Swamp; 6])
                .hand(P0, &[Card::RejoinTheFight])
                .library(P0, &[Card::Island; 3])
                .graveyard(
                    P0,
                    &[Card::GrizzlyBears, Card::HillGiant, Card::SavannahLions],
                )
                .actions(&[
                    ME.casts(Card::RejoinTheFight),
                    Resolve,
                    THEM.picks(Card::GrizzlyBears),
                    Player(P2).picks(Card::HillGiant),
                    ME.controls(Card::GrizzlyBears, 1),
                    ME.controls(Card::HillGiant, 1),
                    ME.has_cards(Zone::Graveyard, 5),
                ]),
        ];
}
