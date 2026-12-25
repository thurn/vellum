// Generated from the card store by `just card header`: notes go below the end marker.
//! Tegan Jovanka {2}{W}
//! Legendary Creature — Human, 2/2
//!
//! Brave Heart — Whenever you attack, target attacking historic creature gets +1/+1 and gains
//! indestructible until end of turn. (Artifacts, legendaries, and Sagas are historic.)
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (unread d14eaea32c77, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeganJovanka
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Historic,
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .flavor_words(&[FlavorWord::new(0, "Brave Heart")])
    .card();
