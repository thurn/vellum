// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown of Suspicion {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/-1.
//! Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it
//! get +2/-1 until end of turn.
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

pub static CARD: CardDef = Printed::CrownOfSuspicion
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, -1)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            CROWNED,
            &[Modification::ModifyPt(2, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(2, Reference::It)])])
    .card();
