// Generated from the card store by `just card header`: notes go below the end marker.
//! Extract Brain {X}{U}{B}
//! Sorcery
//!
//! Target opponent chooses X cards from their hand. Look at those cards. You may cast a spell from
//! among them without paying its mana cost.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENT: Players = target_player();

pub static CARD: CardDef = Printed::ExtractBrain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_hand_count(&OPPONENT, Amount::X),
            look_at(you(), those()),
            may_cast_free(you(), those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRAIN: &str = Card::ExtractBrain;

    pub const SCENARIOS: &[Scenario] = &[
        // X is larger than the hand, so the opponent chooses every card, and only one of the
        // two spells among them may be cast.
        Scenario::new("Extract Brain casts one spell from an opponent's short hand")
            .seats(3)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[BRAIN])
            .hand(P2, &[Card::GrizzlyBears, Card::HillGiant])
            .actions(&[
                ME.casts(BRAIN),
                ME.x(3),
                ME.targets_player(Player(P2)),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::HillGiant),
                Resolve,
                ME.controls(Card::HillGiant, 1),
                Player(P2).has(Zone::Hand, Card::GrizzlyBears, 1),
            ]),
        // The opponent picks one of three cards, two of them alike.
        Scenario::new("Extract Brain offers only the card the opponent picked")
            .battlefield(P0, &[Card::Island, Card::Island, Card::Swamp])
            .hand(P0, &[BRAIN])
            .hand(P1, &[Card::Forest, Card::Forest, Card::HillGiant])
            .actions(&[
                ME.casts(BRAIN),
                ME.x(1),
                Resolve,
                Player(P1).picks(Card::HillGiant),
                ME.chooses(DecisionKind::CastOffer, Card::HillGiant),
                Resolve,
                ME.controls(Card::HillGiant, 1),
                Player(P1).has(Zone::Hand, Card::Forest, 2),
            ]),
    ];
}
