// Generated from the card store by `just card header`: notes go below the end marker.
//! Emrakul's Evangel {2}{G}
//! Creature — Human Horror, 3/2
//!
//! {T}, Sacrifice this creature and any number of other non-Eldrazi creatures: Create a 3/2
//! colorless Eldrazi Horror creature token for each creature sacrificed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELDRAZI_HORROR: CardDef = Token::EldraziHorrorToken.card();

const NON_ELDRAZI_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Subtype(Subtype::Eldrazi)),
]);

pub static CARD: CardDef = Printed::EmrakulsEvangel
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::SACRIFICE,
        CostPart::sacrifice_any_number_of_others(NON_ELDRAZI_CREATURE),
    ]))
    .effect(&create_tokens_arriving(
        you(),
        &ELDRAZI_HORROR,
        Amount::Count(&Objects::Paid(CostAction::Sacrifice)),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&ELDRAZI_HORROR]);
