// Generated from the card store by `just card header`: notes go below the end marker.
//! Throne of Empires {4}
//! Artifact
//!
//! {1}, {T}: Create a 1/1 white Soldier creature token. Create five of those tokens instead if you
//! control artifacts named Crown of Empires and Scepter of Empires.
// End of the generated card header.
// Provisional (unread 36ca00f8e1c9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Throne of Empires
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::ThroneOfEmpires
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&if_else(
            Condition::All(&[
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Named("Crown of Empires"),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Named("Scepter of Empires"),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            ]),
            &create_tokens(you(), &SOLDIER, 5),
            &create_tokens(you(), &SOLDIER, 1),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Token))])])
    .flavor_words(&[FlavorWord::instead_last(0, "")])
    .card()
    .creating(&[&SOLDIER]);
