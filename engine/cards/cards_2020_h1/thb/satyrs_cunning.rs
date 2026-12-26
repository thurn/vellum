// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr's Cunning {R}
//! Sorcery
//!
//! Create a 1/1 red Satyr creature token with "This token can't block."
//! Escape—{2}{R}, Exile two other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (unread b33a89b6711e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Satyr's Cunning
static SATYR: CardDef = Token::SatyrToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::SatyrsCunning
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &SATYR, 1)),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{2}{R}"),
        parts: &[CostPart::exile_other(2, Zone::Graveyard, Filter::Any)],
    }])
    .card()
    .creating(&[&SATYR]);
