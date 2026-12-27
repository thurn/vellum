// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormfront Riders {4}{W}
//! Creature — Human Soldier, 4/3
//!
//! Flying
//! When this creature enters, return two creatures you control to their owner's hand.
//! Whenever this creature or another creature is returned to your hand from the battlefield, create
//! a 1/1 white Soldier creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::StormfrontRiders
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            choose_cards_among(you(), permanents(creature_you_control()), 2),
            return_to_hand(those()),
        ])),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::ReturnedToHand,
            vellum_card::Subject::A(Filter::All(&[creature(), Filter::Owned(&Players::You)])),
        ))
        .effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Returned together with another creature, it sees both of them leave (see CR 603.10a).
        Scenario::new("Stormfront Riders returning itself makes two Soldiers")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::GrizzlyBears,
                ],
            )
            .hand(P0, &[Card::StormfrontRiders])
            .actions(&[
                ME.casts(Card::StormfrontRiders),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, Card::StormfrontRiders),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.controls("Soldier Token", 2),
            ]),
    ];
}
