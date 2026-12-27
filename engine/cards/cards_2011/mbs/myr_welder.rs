// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Welder {3}
//! Artifact Creature — Myr, 1/4
//!
//! Imprint — {T}: Exile target artifact card from a graveyard.
//! This creature has all activated abilities of all cards exiled with it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LENT: Lent = Lent {
    from: LentFrom::ExiledWithThis(Filter::Any),
    which: Lends::Activated,
};

static LEND_ABILITIES: LayerSpec = LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[Modification::Lend(&LENT)],
};

pub static CARD: CardDef = Printed::MyrWelder
    .abilities(&[
        Ability::activated(Cost::TAP)
            .imprint()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&exile_linked(target())),
        Ability::static_ability(&LEND_ABILITIES),
    ])
    .card();
