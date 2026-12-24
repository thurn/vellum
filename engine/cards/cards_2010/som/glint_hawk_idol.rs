// Generated from the card store by `just card header`: notes go below the end marker.
//! Glint Hawk Idol {2}
//! Artifact
//!
//! Whenever another artifact you control enters, you may have this artifact become a 2/2 Bird
//! artifact creature with flying until end of turn.
//! {W}: This artifact becomes a 2/2 Bird artifact creature with flying until end of turn.
// End of the generated card header.
// Provisional (unread 3a3608a3a41d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GlintHawkIdol
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&may(
            you(),
            &modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetSubtype(Subtype::Bird),
                ],
                Duration::EndOfTurn,
            ),
        )),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Bird),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
