// Generated from the card store by `just card header`: notes go below the end marker.
//! West Coast Expansion {X}{U}{U}
//! Sorcery
//!
//! Draw X cards. If X is 5 or more, you may cast a Hero spell from your hand without paying its
//! mana cost.
// End of the generated card header.
// Provisional (unread 81a37c0ead88, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WestCoastExpansion
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::X,
        },
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5)),
            &may_cast_on(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                &CastTerms::FREE.spells(&Filter::Subtype(Subtype::Hero)),
            ),
        ),
    ]))])
    .card();
