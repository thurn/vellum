// Generated from the card store by `just card header`: notes go below the end marker.
//! Possessed Skaab {3}{U}{B}
//! Creature — Zombie, 3/2
//!
//! When this creature enters, return target instant, sorcery, or creature card from your graveyard
//! to your hand.
//! If this creature would die, exile it instead.
// End of the generated card header.
// Provisional (unread 3bcacd6e50f9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PossessedSkaab
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::replacing(&Replacement::this_dies_to(Zone::Exile)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
