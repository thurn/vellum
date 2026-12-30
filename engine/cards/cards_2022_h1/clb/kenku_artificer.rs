// Generated from the card store by `just card header`: notes go below the end marker.
//! Kenku Artificer {2}{U}
//! Creature — Bird Artificer, 1/1
//!
//! Homunculus Servant — When this creature enters, put three +1/+1 counters on up to one target
//! noncreature artifact. That artifact becomes a 0/0 Homunculus artifact creature with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::KenkuArtificer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 3),
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetSubtype(Subtype::Homunculus),
                ],
                Duration::Indefinite,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Artifact))])])
    .flavor_words(&[FlavorWord::new(0, "Homunculus Servant")])
    .card();
