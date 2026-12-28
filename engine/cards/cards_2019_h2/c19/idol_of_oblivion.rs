// Generated from the card store by `just card header`: notes go below the end marker.
//! Idol of Oblivion {2}
//! Artifact
//!
//! {T}: Draw a card. Activate only if you created a token this turn.
//! {8}, {T}, Sacrifice this artifact: Create a 10/10 colorless Eldrazi creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Idol of Oblivion
static ELDRAZI: CardDef = Token::EldraziToken.card();

pub static CARD: CardDef = Printed::IdolOfOblivion
    .abilities(&[
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::TokensCreated, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &ELDRAZI, 1)),
    ])
    .card()
    .creating(&[&ELDRAZI]);
