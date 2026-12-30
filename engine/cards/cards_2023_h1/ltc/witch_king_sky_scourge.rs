// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch-king, Sky Scourge {5}{B}{R}
//! Legendary Creature — Wraith Noble, 5/5
//!
//! Flying
//! Whenever you attack with one or more Wraiths, exile the top X cards of your library, where X is
//! their total power. You may play those cards this turn.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WRAITHS_ATTACK: Trigger = Trigger::attack_with(
    Players::You,
    Filter::Subtype(Subtype::Wraith),
    Declared::at_least(1),
);

pub static CARD: CardDef = Printed::WitchKingSkyScourge
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&WRAITHS_ATTACK)
            .where_x()
            .effect(&sequence(&[
                exile(top_of_library_amount(
                    &you(),
                    &Amount::Power(Objects::Carried),
                )),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ])),
        Ability::undying(),
    ])
    .card();
