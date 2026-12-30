// Generated from the card store by `just card header`: notes go below the end marker.
//! The Cyber-Controller {X}{U}{U}{B}
//! Legendary Artifact Creature — Cyberman, 3/3
//!
//! When The Cyber-Controller enters, each opponent mills X cards. Put all creature cards milled
//! this way onto the battlefield face down under your control. They're 2/2 Cyberman artifact
//! creatures.
//! Other artifact creatures you control get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheCyberController
    .abilities(&[
        when_enters(&sequence(&[
            Effect::Mill {
                player: each_opponent(),
                count: Amount::X,
            },
            Effect::put_face_down_as_typed_artifacts(
                matching(&Objects::Milled, creature()),
                Subtype::Cyberman,
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
