// Generated from the card store by `just card header`: notes go below the end marker.
//! Otterball Antics {1}{U}
//! Sorcery
//!
//! Create a 1/1 blue and red Otter creature token with prowess. If this spell was cast from
//! anywhere other than your hand, put a +1/+1 counter on that creature. (Whenever you cast a
//! noncreature spell, a creature with prowess gets +1/+1 until end of turn.)
//! Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static OTTER: CardDef = Token::OtterToken.abilities(&[Ability::prowess()]).card();

pub static CARD: CardDef = Printed::OtterballAntics
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &OTTER, 1),
        if_then(
            Condition::Any(&[
                Condition::CastFrom(Objects::This, Zone::Graveyard),
                Condition::CastFrom(Objects::This, Zone::Exile),
                Condition::CastFrom(Objects::This, Zone::Library),
                Condition::CastFrom(Objects::This, Zone::Command),
            ]),
            &add_counters(those(), CounterKind::PlusOne, 1),
        ),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .card()
    .creating(&[&OTTER]);
