// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth, Sun's Champion {4}{W}{W}
//! Legendary Planeswalker — Elspeth, loyalty 4
//!
//! +1: Create three 1/1 white Soldier creature tokens.
//! −3: Destroy all creatures with power 4 or greater.
//! −7: You get an emblem with "Creatures you control get +2/+2 and have flying."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elspeth, Sun's Champion
static SOLDIER: CardDef = Token::SoldierTokenW.card();
pub static EMBLEM: CardDef = card(
    "Elspeth, Sun's Champion Emblem",
    &[Face::EMPTY.abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])],
);

pub static CARD: CardDef = Printed::ElspethSunsChampion
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &SOLDIER, 3)),
        Ability::activated(Cost::loyalty(-3)).effect(&destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_least(4),
        ])))),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&SOLDIER, &EMBLEM]);
