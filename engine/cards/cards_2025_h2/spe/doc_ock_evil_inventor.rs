// Generated from the card store by `just card header`: notes go below the end marker.
//! Doc Ock, Evil Inventor {5}{U}{B}
//! Legendary Creature — Human Scientist Villain, 8/8
//!
//! At the beginning of combat on your turn, target noncreature artifact you control becomes an 8/8
//! Robot Villain artifact creature in addition to its other types.
// End of the generated card header.
// Provisional (unread 3272ecfc520e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DocOckEvilInventor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(8), &Amount::Fixed(8)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::AddSubtype(Subtype::Robot),
                    Modification::AddSubtype(Subtype::Villain),
                ],
                Duration::Indefinite,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
