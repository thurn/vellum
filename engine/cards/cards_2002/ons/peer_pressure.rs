// Generated from the card store by `just card header`: notes go below the end marker.
//! Peer Pressure {3}{U}
//! Sorcery
//!
//! Choose a creature type. If you control more creatures of that type than each other player, you
//! gain control of all creatures of that type. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOSEN: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Chosen(ChosenKind::CreatureType),
]);
const MINE: Amount = Amount::Count(&permanents(Filter::All(&[
    CHOSEN,
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::PeerPressure
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        if_then(
            Condition::Compare(
                MINE,
                Comparison::AtLeast,
                Amount::Plus(1, &Amount::Most(Players::EachOther(&Players::You), &MINE)),
            ),
            &modify(
                permanents(CHOSEN),
                &[Modification::Control],
                Duration::Indefinite,
            ),
        ),
    ]))])
    .card();
