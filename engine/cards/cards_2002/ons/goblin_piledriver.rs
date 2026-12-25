// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Piledriver {1}{R}
//! Creature — Goblin Warrior, 1/2
//!
//! Protection from blue (This creature can't be blocked, targeted, dealt damage, or enchanted by
//! anything blue.)
//! Whenever this creature attacks, it gets +2/+0 until end of turn for each other attacking Goblin.
// End of the generated card header.
// Provisional (unread 97ece33d6675, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinPiledriver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLUE,
            ))],
        }),
        whenever_attacks(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Times(
                    2,
                    &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Goblin),
                        Filter::Attacking,
                    ])))),
                ),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
