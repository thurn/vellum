// Generated from the card store by `just card header`: notes go below the end marker.
//! Animating Faerie {2}{U}
//! Creature — Faerie, 2/2
//!
//! Flying
//!
//! Bring to Life {2}{U}
//! Sorcery — Adventure
//!
//! Target noncreature artifact you control becomes a 0/0 artifact creature. Put four +1/+1 counters
//! on it.
// End of the generated card header.
// Provisional (unread 1c1d2e9db98b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AnimatingFaerie,
    PrintedShape::AnimatingFaerie,
    &[
        Printed::AnimatingFaerie.keywords(Keywords::FLYING),
        Printed::BringToLife
            .abilities(&[Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Not(&Filter::Types(Types::CREATURE)),
                        Filter::Whose(&Players::You),
                    ]),
                ))
                .effect(&sequence(&[
                    modify(
                        target(),
                        &[
                            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                        ],
                        Duration::Indefinite,
                    ),
                    add_counters(target(), CounterKind::PlusOne, 4),
                ]))])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])]),
    ],
);
