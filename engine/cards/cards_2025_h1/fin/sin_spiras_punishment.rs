// Generated from the card store by `just card header`: notes go below the end marker.
//! Sin, Spira's Punishment {4}{B}{G}{U}
//! Legendary Creature — Leviathan Avatar, 7/7
//!
//! Flying
//! Whenever Sin enters or attacks, exile a permanent card from your graveyard at random, then
//! create a tapped token that's a copy of that card. If the exiled card is a land card, repeat this
//! process.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::SinSpirasPunishment
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::triggered(&ENTERS_OR_ATTACKS).effect(&repeat_while(
            you(),
            &sequence(&[
                choose_at_random(cards_in(
                    Zone::Graveyard,
                    &you(),
                    Filter::Types(Types::PERMANENT),
                )),
                exile(those()),
                create_copies_arriving(
                    you(),
                    those(),
                    Amount::Fixed(1),
                    None,
                    Arrival {
                        tapped: true,
                        ..Arrival::NONE
                    },
                ),
            ]),
            &Condition::Is(those(), land()),
        ))],
    )
    .card();
