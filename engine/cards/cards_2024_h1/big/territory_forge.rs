// Generated from the card store by `just card header`: notes go below the end marker.
//! Territory Forge {4}{R}
//! Artifact
//!
//! When this artifact enters, if you cast it, exile target artifact or land.
//! This artifact has all activated abilities of the exiled card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LENT: Lent = Lent {
    from: LentFrom::ExiledWithThis(Filter::Any),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::TerritoryForge
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Cast(Objects::This))
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::LAND),
            ])))
            .effect(&exile_linked(target())),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        }),
    ])
    .card();
