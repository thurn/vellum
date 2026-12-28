// Generated from the card store by `just card header`: notes go below the end marker.
//! Triceraton Commander {X}{X}{W}{W}
//! Creature — Dinosaur Soldier, 2/2
//!
//! Flying
//! When this creature enters, create X 2/2 white Dinosaur Soldier creature tokens.
//! Whenever this creature attacks, Dinosaurs you control other than this creature get +1/+1 and
//! gain flying until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Triceraton Commander
static DINOSAUR_SOLDIER: CardDef = Token::DinosaurSoldierToken.card();

pub static CARD: CardDef = Printed::TriceratonCommander
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &DINOSAUR_SOLDIER,
            Amount::X,
            Arrival::NONE,
        )),
        whenever_attacks(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dinosaur),
            ]))),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&DINOSAUR_SOLDIER]);
