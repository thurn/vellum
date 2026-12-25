// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider Food {2}{G}
//! Sorcery
//!
//! Destroy up to one target artifact, enchantment, or creature with flying. Create a Food token.
//! (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 870a5f543145, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::SpiderFood
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(you(), &FOOD, 1),
        ]))])
    .card()
    .creating(&[&FOOD]);
