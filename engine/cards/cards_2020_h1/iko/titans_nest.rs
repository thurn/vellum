// Generated from the card store by `just card header`: notes go below the end marker.
//! Titans' Nest {1}{B}{G}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put
//! that card into your graveyard.)
//! Exile a card from your graveyard: Add {C}. Spend this mana only to cast a spell that's one or
//! more colors without {X} in its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitansNest
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 1)),
        Ability::mana(
            Cost::of_parts(&[CostPart::exile(1, Zone::Graveyard, Filter::Any)]),
            ManaSet::one(ManaColor::Colorless),
        )
        .spent_only(&ManaRestriction {
            cast: Filter::All(&[
                Filter::Not(&Filter::Colorless),
                Filter::Not(&Filter::ManaCostHasX),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
