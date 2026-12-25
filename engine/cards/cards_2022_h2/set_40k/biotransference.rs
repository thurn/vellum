// Generated from the card store by `just card header`: notes go below the end marker.
//! Biotransference {2}{B}{B}
//! Enchantment
//!
//! Creatures you control are artifacts in addition to their other types. The same is true for
//! creature spells you control and creature cards you own that aren't on the battlefield.
//! Whenever you cast an artifact spell, you lose 1 life and create a 2/2 black Necron Warrior
//! artifact creature token.
// End of the generated card header.
// Provisional (unread 834f358b370a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Biotransference
static NECRON_WARRIOR: CardDef = Token::NecronWarriorToken.card();

pub static CARD: CardDef = Printed::Biotransference
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddTypes(Types::ARTIFACT)],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            lose_life(you(), 1),
            create_tokens(you(), &NECRON_WARRIOR, 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card()
    .creating(&[&NECRON_WARRIOR]);
