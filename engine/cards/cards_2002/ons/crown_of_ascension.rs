// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown of Ascension {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
//! Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it
//! gain flying until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Enchanted creature and other creatures that share a creature type with it". The Aura has
/// been sacrificed by then, so the enchanted creature is the one it last enchanted.
const CROWNED: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AnyOf(&[
        Filter::OneOf(&Objects::AttachedTo),
        Filter::SharesCreatureTypeWithObjects(&Objects::AttachedTo),
    ]),
]));

pub static CARD: CardDef = Printed::CrownOfAscension
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            CROWNED,
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(2, Reference::It)])])
    .card();
