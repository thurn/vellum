// Generated from the card store by `just card header`: notes go below the end marker.
//! Trumpeting Gnarr {1}{G}{U}
//! Creature — Beast, 3/3
//!
//! Mutate {3}{G/U}{G/U} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Whenever this creature mutates, create a 3/3 green Beast creature token.
// End of the generated card header.
// Provisional (unread e6bc1e50c1b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Trumpeting Gnarr
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::TrumpetingGnarr
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&create_tokens(you(), &BEAST, 1)),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{3}{G/U}{G/U}"), 1)])
    .card()
    .creating(&[&BEAST]);
