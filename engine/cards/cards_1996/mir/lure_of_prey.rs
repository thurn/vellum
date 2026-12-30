// Generated from the card store by `just card header`: notes go below the end marker.
//! Lure of Prey {2}{G}{G}
//! Instant
//!
//! Cast this spell only if an opponent cast a creature spell this turn.
//! You may put a green creature card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LureOfPrey
    .cast_only_if(&Condition::CastSpellThisTurn(
        Players::EachOpponent,
        &Filter::Types(Types::CREATURE),
    ))
    .abilities(&[Ability::spell().effect(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(
                Zone::Hand,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            ),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Lure of Prey answers an opponent's creature spell with a green creature",
            )
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
            )
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::LureOfPrey, Prop::GreenCreature])
            .hand(P1, &[Prop::FlashCreature])
            .actions(&[
                ME.passes(),
                THEM.casts(Prop::FlashCreature),
                ME.casts(Card::LureOfPrey),
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                ME.controls(Prop::GreenCreature, 1),
                Resolve,
                THEM.controls(Prop::FlashCreature, 1),
            ]),
        ];
}
