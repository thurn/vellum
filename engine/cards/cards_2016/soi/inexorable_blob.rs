// Generated from the card store by `just card header`: notes go below the end marker.
//! Inexorable Blob {2}{G}
//! Creature — Ooze, 3/3
//!
//! Delirium — Whenever this creature attacks, if there are four or more card types among cards in
//! your graveyard, create a 3/3 green Ooze creature token that's tapped and attacking.
// End of the generated card header.
// Provisional (unread bcba5c072d14, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Inexorable Blob
static OOZE: CardDef = Token::OozeToken.card();

pub static CARD: CardDef = Printed::InexorableBlob
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .effect(&create_attacking_tokens(you(), &OOZE, 1, each_opponent()))])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card()
    .creating(&[&OOZE]);
