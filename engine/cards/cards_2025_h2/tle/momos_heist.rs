// Generated from the card store by `just card header`: notes go below the end marker.
//! Momo's Heist {2}{R}
//! Sorcery
//!
//! Gain control of target artifact. Untap it. It gains haste. At the beginning of the next end
//! step, sacrifice it.
// End of the generated card header.
// Provisional (unread c432af5ffbb6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MomosHeist
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::Indefinite),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
