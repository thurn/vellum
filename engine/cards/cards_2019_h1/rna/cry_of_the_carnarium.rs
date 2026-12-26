// Generated from the card store by `just card header`: notes go below the end marker.
//! Cry of the Carnarium {1}{B}{B}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn. Exile all creature cards in all graveyards that were
//! put there from the battlefield this turn. If a creature would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures that would die: those on the battlefield as they do, whenever they came.
static DYING: Filter = Filter::All(&[creature(), Filter::InZone(Zone::Battlefield)]);

pub static CARD: CardDef = Printed::CryOfTheCarnarium
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature()),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
        exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::PutIntoGraveyardThisTurn {
                    from: Some(Zone::Battlefield),
                },
            ]),
        }),
        replace_until(
            &Replacement::put_into(&DYING, Zone::Graveyard, Zone::Exile),
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
