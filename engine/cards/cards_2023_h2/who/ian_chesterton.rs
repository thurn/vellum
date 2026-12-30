// Generated from the card store by `just card header`: notes go below the end marker.
//! Ian Chesterton {2}{W}
//! Legendary Creature — Human Scientist, 2/3
//!
//! Science Teacher — Each Saga spell you cast has replicate. The replicate cost is equal to its
//! mana cost. (When you cast that Saga, copy it for each time you paid its replicate cost. Copies
//! of Saga spells become tokens.)
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IanChesterton
    .abilities(&[
        Ability::rule_change(&RuleChange::spells_have_replicate(Filter::Subtype(
            Subtype::Saga,
        ))),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .flavor_words(&[FlavorWord::new(0, "Science Teacher")])
    .card();
