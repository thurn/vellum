// Generated from the card store by `just card header`: notes go below the end marker.
//! Mica, Reader of Ruins {3}{R}
//! Legendary Creature — Human Artificer, 4/4
//!
//! Ward—Pay 3 life. (Whenever this creature becomes the target of a spell or ability an opponent
//! controls, counter it unless that player pays 3 life.)
//! Whenever you cast an instant or sorcery spell, you may sacrifice an artifact. If you do, copy
//! that spell and you may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MicaReaderOfRuins
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(3)])),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                may(
                    you(),
                    &sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
                ),
                if_then(Condition::Did, &copy_spell(Objects::TriggeredOn)),
            ],
        )),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
