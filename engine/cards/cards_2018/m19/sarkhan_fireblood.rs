// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan, Fireblood {1}{R}{R}
//! Legendary Planeswalker — Sarkhan, loyalty 3
//!
//! +1: You may discard a card. If you do, draw a card.
//! +1: Add two mana in any combination of colors. Spend this mana only to cast Dragon spells.
//! −7: Create four 5/5 red Dragon creature tokens with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Sarkhan, Fireblood
static DRAGON: CardDef = Token::DragonTokenR55.keywords(Keywords::FLYING).card();

static DRAGON_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Subtype(Subtype::Dragon),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::SarkhanFireblood
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::activated(Cost::loyalty(1)).effect(&add_restricted_mana_in_any_combination(
            you(),
            Amount::Fixed(2),
            &DRAGON_SPELLS,
        )),
        Ability::activated(Cost::loyalty(-7)).effect(&create_tokens(you(), &DRAGON, 4)),
    ])
    .card()
    .creating(&[&DRAGON]);
