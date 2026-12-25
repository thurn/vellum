// Generated from the card store by `just card header`: notes go below the end marker.
//! Exploding Borders {2}{R}{G}
//! Sorcery
//!
//! Domain — Search your library for a basic land card, put that card onto the battlefield tapped,
//! then shuffle. Exploding Borders deals X damage to target player or planeswalker, where X is the
//! number of basic land types among lands you control.
// End of the generated card header.
// Provisional (unread 5c85cdd35344, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ExplodingBorders
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();
