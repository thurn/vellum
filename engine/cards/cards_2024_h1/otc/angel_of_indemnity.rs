// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Indemnity {5}{W}
//! Creature — Angel Warrior, 5/5
//!
//! Flying, lifelink
//! When this creature enters, return target permanent card with mana value 4 or less from your
//! graveyard to the battlefield.
//! Encore {6}{W}{W} ({6}{W}{W}, Exile this card from your graveyard: For each opponent, create a
//! token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread 2609c119abbe, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfIndemnity
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(4),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::encore(
            mana("{6}{W}{W}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();
