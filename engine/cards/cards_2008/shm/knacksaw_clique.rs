// Generated from the card store by `just card header`: notes go below the end marker.
//! Knacksaw Clique {3}{U}
//! Creature — Faerie Rogue, 1/4
//!
//! Flying
//! {1}{U}, {Q}: Target opponent exiles the top card of their library. Until end of turn, you may
//! play that card. ({Q} is the untap symbol.)
// End of the generated card header.
// Provisional (unread 7b30a4f818ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnacksawClique
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::UNTAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                exile(top_of_library(&target_player(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played(),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
