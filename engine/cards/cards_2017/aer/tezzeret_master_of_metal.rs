// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret, Master of Metal {4}{U}{B}
//! Legendary Planeswalker — Tezzeret, loyalty 5
//!
//! +1: Reveal cards from the top of your library until you reveal an artifact card. Put that card
//! into your hand and the rest on the bottom of your library in a random order.
//! −3: Target opponent loses life equal to the number of artifacts you control.
//! −8: Gain control of all artifacts and creatures target opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretMasterOfMetal
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&reveal_until_then(
            you(),
            Filter::Types(Types::ARTIFACT),
            &Revealed {
                found: PutTo::Hand { reveal: false },
                rest: LibraryRest::Bottom(LibraryOrder::Random),
                matches: 1,
            },
        )),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            }),
        Ability::activated(Cost::loyalty(-8))
            .target(&TargetSpec::opponent())
            .effect(&modify(
                permanents_controlled_by(
                    &target_player(),
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                ),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
