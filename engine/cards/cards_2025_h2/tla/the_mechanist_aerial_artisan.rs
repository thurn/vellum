// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mechanist, Aerial Artisan {2}{U}
//! Legendary Creature — Human Artificer Ally, 1/3
//!
//! Whenever you cast a noncreature spell, create a Clue token. (It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! {T}: Until end of turn, target artifact token you control becomes a 3/1 Construct artifact
//! creature with flying.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef =
    Printed::TheMechanistAerialArtisan
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .effect(&create_tokens(you(), &CLUE, 1)),
            Ability::activated(Cost::TAP)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::Token,
                    ]),
                ))
                .effect(&modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(1)),
                        Modification::AddKeywords(Keywords::FLYING),
                        Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                        Modification::SetSubtype(Subtype::Construct),
                    ],
                    Duration::EndOfTurn,
                )),
        ])
        .card()
        .creating(&[&CLUE]);
