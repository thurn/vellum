// Generated from the card store by `just card header`: notes go below the end marker.
//! Civil Servant {G}{W}
//! Creature — Cat Citizen, 2/3
//!
//! Whenever this creature attacks, you may tap another untapped Citizen you control. If you do,
//! this creature gets +1/+0 and gains lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_CITIZENS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Citizen),
    yours(),
    Filter::Not(&Filter::Tapped),
    Filter::Not(&Filter::OneOf(&Objects::This)),
]));

pub static CARD: CardDef = Printed::CivilServant
    .abilities(&[whenever_attacks(&sequence(&[
        may_choose(you(), OTHER_CITIZENS, Prompt::new(Purpose::Choose).most(1)),
        Effect::Tap(those()),
        if_then(
            if_you_do(),
            &modify(
                this(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
