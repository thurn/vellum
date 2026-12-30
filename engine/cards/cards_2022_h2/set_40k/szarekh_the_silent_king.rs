// Generated from the card store by `just card header`: notes go below the end marker.
//! Szarekh, the Silent King {1}{B}{B}{B}
//! Legendary Artifact Creature — Necron, 3/4
//!
//! Flying
//! My Will Be Done — Whenever Szarekh attacks, mill three cards. You may put an artifact creature
//! card or Vehicle card from among the cards milled this way into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SzarekhTheSilentKing
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sequence(&[
        mill(you(), 3),
        may_choose(
            you(),
            Objects::Matching(
                &those(),
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
            ),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::The(ReferenceNoun::Card))])])
    .flavor_words(&[FlavorWord::new(0, "My Will Be Done")])
    .card();
