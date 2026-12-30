// Generated from the card store by `just card header`: notes go below the end marker.
//! Heavenly Blademaster {5}{W}
//! Creature — Angel, 3/6
//!
//! Flying, double strike
//! When this creature enters, you may attach any number of Auras and Equipment you control to it.
//! Other creatures you control get +1/+1 for each Aura and Equipment attached to this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACHMENTS_ON_IT: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]),
    Filter::AttachedTo(&Objects::This),
]));

/// "Auras and Equipment you control" that could go onto this creature: an Aura that couldn't
/// enchant it isn't offered.
const YOURS: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Aura),
            Filter::CouldEnchant(&Objects::This),
        ]),
        Filter::Subtype(Subtype::Equipment),
    ]),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::HeavenlyBlademaster
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&may(
            you(),
            &sequence(&[
                choose_any_number(you(), permanents(YOURS), Prompt::new(Purpose::AttachEach)),
                attach(those(), this()),
            ]),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&ATTACHMENTS_ON_IT),
                &Amount::Count(&ATTACHMENTS_ON_IT),
                PtSigns::Plus,
            )],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
