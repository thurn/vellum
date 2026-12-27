// Generated from the card store by `just card header`: notes go below the end marker.
//! Devout Invocation {6}{W}
//! Sorcery
//!
//! Tap any number of untapped creatures you control. Create a 4/4 white Angel creature token with
//! flying for each creature tapped this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Devout Invocation
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DevoutInvocation
    .abilities(&[Ability::spell().effect(&sequence(&[
        sequence(&[
            choose_any_number(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Tapped)]),
                ),
                Prompt::new(Purpose::Choose),
            ),
            Effect::Tap(those()),
        ]),
        create_tokens_arriving(you(), &ANGEL, Amount::ThatMany, Arrival::NONE),
    ]))])
    .card()
    .creating(&[&ANGEL]);
