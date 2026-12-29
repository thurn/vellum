// Generated from the card store by `just card header`: notes go below the end marker.
//! Cynette, Jelly Drover {3}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! When Cynette enters or dies, create a 1/1 blue Jellyfish creature token with flying.
//! Creatures you control with flying get +1/+1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JELLYFISH: CardDef = unprinted_token(
    "Jellyfish Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Jellyfish]),
    Colors::BLUE,
    Some((1, 1)),
)
.keywords(Keywords::FLYING)
.card();
static JOINED_EFFECT_1: Effect = create_tokens(you(), &JELLYFISH, 1);

pub static CARD: CardDef = Printed::CynetteJellyDrover
    .abilities(&[
        when_enters(&JOINED_EFFECT_1),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLYING),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card()
    .creating(&[&JELLYFISH]);
