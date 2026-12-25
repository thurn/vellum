// Generated from the card store by `just card header`: notes go below the end marker.
//! Revolutionist {5}{R}
//! Creature — Human Wizard, 3/3
//!
//! When this creature enters, return target instant or sorcery card from your graveyard to your
//! hand.
//! Madness {3}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 23c61ca2d8fd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Revolutionist
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{3}{R}"))])
    .card();
