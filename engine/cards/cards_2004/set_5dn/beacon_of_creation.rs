// Generated from the card store by `just card header`: notes go below the end marker.
//! Beacon of Creation {3}{G}
//! Sorcery
//!
//! Create a 1/1 green Insect creature token for each Forest you control. Shuffle Beacon of Creation
//! into its owner's library.
// End of the generated card header.
// Provisional (unread e1ce07dc6310, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Beacon of Creation
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::BeaconOfCreation
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(
            you(),
            &INSECT,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        ),
        shuffle_into(Players::OwnerOf(this()), this()),
    ]))])
    .card()
    .creating(&[&INSECT]);
