// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Soultiller {3}{G}{G}
//! Creature — Elf Mutant, 5/4
//!
//! When this creature dies, choose a creature type. Shuffle all creature cards of that type from
//! your graveyard into your library.
// End of the generated card header.
// Provisional (unread a0423e328c1c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishSoultiller
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        shuffle_into(
            you(),
            cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]),
            ),
        ),
    ]))])
    .card();
