// Generated from the card store by `just card header`: notes go below the end marker.
//! Monument to Perfection {2}
//! Artifact
//!
//! {3}, {T}: Search your library for a basic, Sphere, or Locus land card, reveal it, put it into
//! your hand, then shuffle.
//! {3}: This artifact becomes a 9/9 Phyrexian Construct artifact creature, loses all abilities, and
//! gains indestructible and toxic 9. Activate only if there are nine or more lands with different
//! names among the basic, Sphere, and Locus lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KINDS: Filter = Filter::AnyOf(&[
    Filter::Supertypes(Supertypes::BASIC),
    Filter::Subtype(Subtype::Sphere),
    Filter::Subtype(Subtype::Locus),
]);

/// "Nine or more lands with different names among the basic, Sphere, and Locus lands you control"
static NINE_NAMES: Condition = Condition::Compare(
    Amount::Distinct(
        Quality::Name,
        &permanents(Filter::All(&[land(), KINDS, yours()])),
    ),
    Comparison::AtLeast,
    Amount::Fixed(9),
);

pub static CARD: CardDef = Printed::MonumentToPerfection
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[KINDS, land()]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::mana(mana("{3}")))
            .only_if(&NINE_NAMES)
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(9), &Amount::Fixed(9)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::AddSubtype(Subtype::Phyrexian),
                    Modification::AddSubtype(Subtype::Construct),
                    Modification::LoseAllAbilities,
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            )),
    ])
    .grants(&[Ability::toxic(9)])
    .card();
