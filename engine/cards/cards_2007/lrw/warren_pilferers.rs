// Generated from the card store by `just card header`: notes go below the end marker.
//! Warren Pilferers {4}{B}
//! Creature — Goblin Rogue, 3/3
//!
//! When this creature enters, return target creature card from your graveyard to your hand. If that
//! card is a Goblin card, this creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread d26dbbb72c8c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarrenPilferers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Is(those(), Filter::Subtype(Subtype::Goblin)),
                &modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
