// Generated from the card store by `just card header`: notes go below the end marker.
//! Neurok Transmuter {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! {U}: Target creature becomes an artifact in addition to its other types until end of turn.
//! {U}: Until end of turn, target artifact creature becomes blue and isn't an artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeurokTransmuter
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddTypes(Types::ARTIFACT)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetColors(Colors::BLUE),
                    Modification::RemoveTypes(Types::ARTIFACT),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
