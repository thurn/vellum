// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu Chronicler {1}{R}
//! Creature — Human Wizard, 1/3
//!
//! Kicker {3}{R} (You may pay an additional {3}{R} as you cast this spell.)
//! When this creature enters, if it was kicked, return target instant or sorcery card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 169bbd264e21, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhituChronicler
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
