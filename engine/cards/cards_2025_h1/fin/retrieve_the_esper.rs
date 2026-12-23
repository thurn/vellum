// Generated from the card store by `just card header`: notes go below the end marker.
//! Retrieve the Esper {3}{U}
//! Sorcery
//!
//! Create a 3/3 blue Robot Warrior artifact creature token. Then if this spell was cast from a
//! graveyard, put two +1/+1 counters on that token.
//! Flashback {5}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ROBOT_WARRIOR: CardDef = Token::RobotWarriorToken.card();

pub static CARD: CardDef = Printed::RetrieveTheEsper
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &ROBOT_WARRIOR, 1),
        if_then(
            Condition::CastFrom(Objects::This, Zone::Graveyard),
            &add_counters(those(), CounterKind::PlusOne, 2),
        ),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{U}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ROBOT_WARRIOR]);
