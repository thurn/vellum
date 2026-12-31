// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Blob {3}{G}{G}
//! Creature — Ooze, */*+1
//!
//! Consuming Blob's power is equal to the number of card types among cards in your graveyard and
//! its toughness is equal to that number plus 1.
//! At the beginning of your end step, create a green Ooze creature token with "This token's power
//! is equal to the number of card types among cards in your graveyard and its toughness is equal to
//! that number plus 1."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TYPES: Amount = Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You));
static OOZE: CardDef = Token::OozeToken
    .without_power_toughness()
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&TYPES, &Amount::Plus(1, &TYPES))],
    })])
    .card();
pub static CARD: CardDef = Printed::ConsumingBlob
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&TYPES, &Amount::Plus(1, &TYPES))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
            you(),
            &OOZE,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&OOZE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Dress Down leaves the token no ability and it has no size of its own, so it is 0/0
        // and dies, though the Ooze printing shows */*+1.
        Scenario::new("without its ability the token dies")
            .interaction(&[Card::DressDown])
            .hand(P0, &[Card::DressDown])
            .battlefield(P0, &[Card::ConsumingBlob, Card::Island, Card::Island])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(Token::OozeToken.name, 1),
                ME.casts(Card::DressDown),
                Resolve,
                ME.controls(Token::OozeToken.name, 0),
            ]),
    ];
}
