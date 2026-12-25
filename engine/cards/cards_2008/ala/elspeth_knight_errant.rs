// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth, Knight-Errant {2}{W}{W}
//! Legendary Planeswalker — Elspeth, loyalty 4
//!
//! +1: Create a 1/1 white Soldier creature token.
//! +1: Target creature gets +3/+3 and gains flying until end of turn.
//! −8: You get an emblem with "Artifacts, creatures, enchantments, and lands you control have
//! indestructible."
// End of the generated card header.
// Provisional (unread 4a1fbeb88df8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elspeth, Knight-Errant
static SOLDIER: CardDef = Token::SoldierToken.card();
pub static EMBLEM: CardDef = card(
    "Elspeth, Knight-Errant Emblem",
    &[Face::EMPTY.abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
                Filter::Types(Types::LAND),
            ]),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])],
);

pub static CARD: CardDef = Printed::ElspethKnightErrant
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &SOLDIER, 1)),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&SOLDIER, &EMBLEM]);
