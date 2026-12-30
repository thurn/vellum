// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmic Intervention {3}{W}
//! Instant
//!
//! If a permanent you control would be put into a graveyard from the battlefield this turn, exile
//! it instead. Return it to the battlefield under its owner's control at the beginning of the next
//! end step.
//! Foretell {1}{W} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RETURNED_LATER: Replacement =
    Replacement::exiles_dying_until_end_step(&Filter::Whose(&Players::You), 1);

pub static CARD: CardDef = Printed::CosmicIntervention
    .abilities(&[
        Ability::spell().effect(&replace_until(&RETURNED_LATER, Duration::EndOfTurn)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{W}"))])
    .card();
