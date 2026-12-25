// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnivorous Canopy {2}{G}
//! Sorcery
//!
//! Destroy target artifact, enchantment, or creature with flying. If that permanent's mana value
//! was 3 or less, proliferate. (Choose any number of permanents and/or players, then give each
//! another counter of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarnivorousCanopy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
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
            if_then(
                Condition::Is(those(), mana_value_at_most(3)),
                &Effect::Proliferate,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();
