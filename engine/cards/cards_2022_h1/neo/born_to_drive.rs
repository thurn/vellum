// Generated from the card store by `just card header`: notes go below the end marker.
//! Born to Drive {2}{W}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! As long as enchanted permanent is a creature, it gets +1/+1 for each creature and/or Vehicle you
//! control.
//! Channel — {2}{W}, Discard this card: Create two 1/1 colorless Pilot creature tokens with "This
//! token crews Vehicles as though its power were 2 greater."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CREWING_PILOT;

/// "Each creature and/or Vehicle you control": a Vehicle that is a creature counts once.
const CREWS_AND_VEHICLES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Vehicle)]),
    yours(),
])));

pub static CARD: CardDef = Printed::BornToDrive
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            creature(),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(Objects::AttachedTo, creature())),
            modifications: &[Modification::pt_by(
                &CREWS_AND_VEHICLES,
                &CREWS_AND_VEHICLES,
                PtSigns::Plus,
            )],
        }),
        Ability::channel(mana("{2}{W}")).effect(&create_tokens(you(), &CREWING_PILOT, 2)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&CREWING_PILOT]);
