// Generated from the card store by `just card header`: notes go below the end marker.
//! Volrath's Laboratory {5}
//! Artifact
//!
//! As this artifact enters, choose a color and a creature type.
//! {5}, {T}: Create a 2/2 creature token of the chosen color and type.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE: CardDef = Token::CreatureToken
    .abilities(&[Ability::sized_by_x()])
    .card();

pub static CARD: CardDef = Printed::VolrathsLaboratory
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(
            ChosenKind::ColorAndCreatureType,
        )),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&Effect::Bring(
            Bring::SizedTokensOfChosen(&SizedTokens {
                player: Players::You,
                token: &CREATURE,
                count: Amount::Fixed(1),
                size: Amount::Fixed(2),
            }),
        )),
    ])
    .card()
    .creating(&[&CREATURE]);
