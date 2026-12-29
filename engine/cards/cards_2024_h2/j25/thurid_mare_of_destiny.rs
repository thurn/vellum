// Generated from the card store by `just card header`: notes go below the end marker.
//! Thurid, Mare of Destiny {2}{W}{W}
//! Legendary Creature — Pegasus, 2/4
//!
//! Flying, lifelink
//! Whenever you cast a Pegasus, Unicorn, or Horse creature spell, copy it. (The copy becomes a
//! token.)
//! Other Pegasi, Unicorns, and Horses you control get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Pegasus),
            Filter::Subtype(Subtype::Unicorn),
            Filter::Subtype(Subtype::Horse),
        ]),
    ]),
);

pub static CARD: CardDef = Printed::ThuridMareOfDestiny
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&copy_spell_keeping_targets(Objects::TriggeredOn)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Pegasus),
                    Filter::Subtype(Subtype::Unicorn),
                    Filter::Subtype(Subtype::Horse),
                ]),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
