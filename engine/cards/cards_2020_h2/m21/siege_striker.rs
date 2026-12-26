// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege Striker {2}{W}
//! Creature — Human Soldier, 1/1
//!
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! Whenever this creature attacks, you may tap any number of untapped creatures you control. This
//! creature gets +1/+1 until end of turn for each creature tapped this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiegeStriker
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[whenever_attacks(&sequence(&[
        sequence(&[
            choose_any_number(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Tapped)]),
                ),
                Prompt::new(Purpose::Choose),
            ),
            Effect::Tap(those()),
        ]),
        modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::ThatMany,
                &Amount::ThatMany,
            )],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
