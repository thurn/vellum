// Generated from the card store by `just card header`: notes go below the end marker.
//! Cubwarden {3}{W}
//! Creature — Cat, 3/5
//!
//! Mutate {2}{W}{W} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Lifelink
//! Whenever this creature mutates, create two 1/1 white Cat creature tokens with lifelink.
// End of the generated card header.
// Provisional (unread dcb234523417, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cubwarden
static CAT: CardDef = Token::CatToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::Cubwarden
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&create_tokens(you(), &CAT, 2)),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{2}{W}{W}"), 1)])
    .card()
    .creating(&[&CAT]);
