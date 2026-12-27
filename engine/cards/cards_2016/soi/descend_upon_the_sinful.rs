// Generated from the card store by `just card header`: notes go below the end marker.
//! Descend upon the Sinful {4}{W}{W}
//! Sorcery
//!
//! Exile all creatures.
//! Delirium — Create a 4/4 white Angel creature token with flying if there are four or more card
//! types among cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Descend upon the Sinful
static ANGEL: CardDef = Token::AngelTokenW44.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DescendUponTheSinful
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(Filter::Types(Types::CREATURE))),
        if_then(
            Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &create_tokens(you(), &ANGEL, 1),
        ),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Delirium")])
    .card()
    .creating(&[&ANGEL]);
