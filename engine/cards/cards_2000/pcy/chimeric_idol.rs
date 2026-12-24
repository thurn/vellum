// Generated from the card store by `just card header`: notes go below the end marker.
//! Chimeric Idol {3}
//! Artifact
//!
//! {0}: Tap all lands you control. This artifact becomes a 3/3 Turtle artifact creature until end
//! of turn.
// End of the generated card header.
// Provisional (unread e1339a53a474, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChimericIdol
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&sequence(&[
            Effect::Tap(permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetSubtype(Subtype::Turtle),
                ],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
