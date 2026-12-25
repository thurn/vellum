// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Power Suit {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each Aura and Equipment attached to it and has ward {2}.
//! (Whenever equipped creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 3b1a58b11342, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranPowerSuit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Aura),
                            Filter::Subtype(Subtype::Equipment),
                        ]),
                        Filter::AttachedTo(&Objects::AttachedTo),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Aura),
                            Filter::Subtype(Subtype::Equipment),
                        ]),
                        Filter::AttachedTo(&Objects::AttachedTo),
                    ]))),
                    PtSigns::Plus,
                ),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
