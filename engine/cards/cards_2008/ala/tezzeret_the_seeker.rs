// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret the Seeker {3}{U}{U}
//! Legendary Planeswalker — Tezzeret, loyalty 4
//!
//! +1: Untap up to two target artifacts.
//! −X: Search your library for an artifact card with mana value X or less, put it onto the
//! battlefield, then shuffle.
//! −5: Artifacts you control become artifact creatures with base power and toughness 5/5 until end
//! of turn.
// End of the generated card header.
// Provisional (unread d17151c5ab3c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretTheSeeker
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::loyalty_x()).effect(&search(
            you(),
            Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most_x()]),
            Found::OntoBattlefield,
        )),
        Ability::activated(Cost::loyalty(-5)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
