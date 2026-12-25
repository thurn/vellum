// Generated from the card store by `just card header`: notes go below the end marker.
//! Glitch Interpreter {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! When this creature enters, if you control no face-down permanents, return this creature to its
//! owner's hand and manifest dread.
//! Whenever one or more colorless creatures you control deal combat damage to a player, draw a
//! card.
// End of the generated card header.
// Provisional (unread e0e3b1006c17, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colorless,
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::GlitchInterpreter
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::FaceDown,
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sequence(&[return_to_hand(this()), manifest_dread(you())])),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
