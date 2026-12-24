// Generated from the card store by `just card header`: notes go below the end marker.
//! Woe Strider {2}{B}
//! Creature — Horror, 3/2
//!
//! When this creature enters, create a 0/1 white Goat creature token.
//! Sacrifice another creature: Scry 1.
//! Escape—{3}{B}{B}, Exile four other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with two +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 206d61aef29e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Woe Strider
static GOAT: CardDef = Token::GoatToken.card();

pub static CARD: CardDef = Printed::WoeStrider
    .abilities(&[
        when_enters(&create_tokens(you(), &GOAT, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&scry(you(), 1)),
        Ability::escape(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&Condition::Paid(CastingKind::Escape)),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{3}{B}{B}"),
        parts: &[CostPart::exile_other(4, Zone::Graveyard, Filter::Any)],
    }])
    .card()
    .creating(&[&GOAT]);
