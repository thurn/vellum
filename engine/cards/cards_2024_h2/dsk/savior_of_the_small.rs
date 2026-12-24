// Generated from the card store by `just card header`: notes go below the end marker.
//! Savior of the Small {3}{W}
//! Creature — Kor Survivor, 3/4
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, return target
//! creature card with mana value 3 or less from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaviorOfTheSmall
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();
