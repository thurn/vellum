// Generated from the card store by `just card header`: notes go below the end marker.
//! Subterranean Schooner {1}{U}
//! Artifact — Vehicle, 3/4
//!
//! Whenever this Vehicle attacks, target creature that crewed it this turn explores. (Reveal the
//! top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1
//! counter on that creature, then put the card back or put it into your graveyard.)
//! Crew 1
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature that crewed it this turn".
const CREW_MEMBER: TargetSpec = TargetSpec::permanent(Filter::All(&[
    creature(),
    Filter::CrewedOrSaddledThisThisTurn,
]));

pub static CARD: CardDef = Printed::SubterraneanSchooner
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&CREW_MEMBER)
            .effect(&explore(target())),
        Ability::crew(1),
    ])
    .card();
