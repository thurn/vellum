// Generated from the card store by `just card header`: notes go below the end marker.
//! Maskwood Nexus {4}
//! Artifact
//!
//! Creatures you control are every creature type. The same is true for creature spells you control
//! and creature cards you own that aren't on the battlefield.
//! {3}, {T}: Create a 2/2 blue Shapeshifter creature token with changeling. (It is every creature
//! type.)
// End of the generated card header.
// Provisional (unread 933b764de05a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Maskwood Nexus
static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

pub static CARD: CardDef = Printed::MaskwoodNexus
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddEveryCreatureType],
        }),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &SHAPESHIFTER,
            1,
        )),
    ])
    .card()
    .creating(&[&SHAPESHIFTER]);
