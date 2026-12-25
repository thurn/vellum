// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Hooligan {3}{R}
//! Creature — Human Peasant, 3/3
//!
//! Whenever this creature attacks, it gets +1/+0 until end of turn for each attacking creature. If
//! a Rat is attacking, this creature gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKERS: Amount =
    Amount::Count(&permanents(Filter::All(&[creature(), Filter::Attacking])));

pub static CARD: CardDef = Printed::ChargingHooligan
    .abilities(&[whenever_attacks(&sequence(&[
        modify(
            this(),
            &[Modification::ModifyPtBy {
                power: &ATTACKERS,
                toughness: &Amount::Fixed(0),
                signs: PtSigns::Plus,
            }],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Rat),
                    Filter::Attacking,
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
