// Generated from the card store by `just card header`: notes go below the end marker.
//! Mr. Foxglove {2}{G}{W}{U}
//! Legendary Creature — Fox Rogue, 3/5
//!
//! Lifelink
//! Whenever Mr. Foxglove attacks, draw cards equal to the number of cards in defending player's
//! hand minus the number of cards in your hand. If you didn't draw cards this way, you may put a
//! creature card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MrFoxglove
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Difference(
                &Amount::Count(&hand_of(&Players::DefendingPlayer)),
                &Amount::Count(&hand_of(&Players::You)),
            ),
        },
        if_then(
            Condition::Not(&Condition::Did),
            &sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ]),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Quantum Riddler's replacement adds a card to the draw, which still counts as
        // drawing this way.
        Scenario::new("Mr. Foxglove's draw, increased by Quantum Riddler, offers no creature")
            .interaction(&[Card::QuantumRiddler])
            .battlefield(P0, &[Card::MrFoxglove, Card::QuantumRiddler])
            .hand(P1, &[Card::Island])
            .library(P0, &[Card::GrizzlyBears; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::MrFoxglove),
                ME.done_attacking(),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.controls(Card::GrizzlyBears, 0),
            ]),
        // Only a creature card can be put onto the battlefield, so a hand with none asks nothing.
        Scenario::new("Mr. Foxglove with no card to draw and no creature card puts nothing")
            .battlefield(P0, &[Card::MrFoxglove])
            .hand(P0, &[Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::MrFoxglove),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
        // Only Foxglove's controller may put a creature card from hand.
        Scenario::new("Mr. Foxglove with no card to draw lets only its controller put a creature")
            .battlefield(P0, &[Card::MrFoxglove])
            .hand(P0, &[Card::GrizzlyBears])
            .hand(P1, &[Card::GrizzlyBears])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::MrFoxglove),
                Resolve,
                ME.chooses(DecisionKind::ChooseUpTo, Card::GrizzlyBears),
                ME.controls(Card::GrizzlyBears, 1),
                THEM.controls(Card::GrizzlyBears, 0),
            ]),
    ];
}
