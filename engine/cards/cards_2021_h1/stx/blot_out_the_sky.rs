// Generated from the card store by `just card header`: notes go below the end marker.
//! Blot Out the Sky {X}{W}{B}
//! Sorcery
//!
//! Create X tapped 2/1 white and black Inkling creature tokens with flying. If X is 6 or more,
//! destroy all noncreature, nonland permanents.
// End of the generated card header.
// Provisional (unread 4c568276969e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Blot Out the Sky
static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BlotOutTheSky
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(you(), &INKLING, Amount::X, Arrival::TAPPED),
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(6)),
            &destroy(permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&Filter::Types(Types::LAND)),
            ]))),
        ),
    ]))])
    .card()
    .creating(&[&INKLING]);
