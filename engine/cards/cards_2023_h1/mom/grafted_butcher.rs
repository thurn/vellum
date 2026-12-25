// Generated from the card store by `just card header`: notes go below the end marker.
//! Grafted Butcher {1}{B}
//! Creature — Phyrexian Samurai, 2/2
//!
//! When this creature enters, Phyrexians you control gain menace until end of turn.
//! Other Phyrexians you control get +1/+1.
//! {3}{B}, Sacrifice an artifact or creature: Return this card from your graveyard to the
//! battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraftedButcher
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Phyrexian),
            ])),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Phyrexian),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(
            mana("{3}{B}"),
            &[CostPart::sacrifice(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]))],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .effect(&return_to_battlefield(this())),
    ])
    .card();

