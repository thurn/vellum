// Generated from the card store by `just card header`: notes go below the end marker.
//! Annie Flash, the Veteran {3}{R}{G}{W}
//! Legendary Creature — Human Rogue, 4/5
//!
//! Flash
//! When Annie Flash enters, if you cast it, return target permanent card with mana value 3 or less
//! from your graveyard to the battlefield tapped.
//! Whenever Annie Flash becomes tapped, exile the top two cards of your library. You may play those
//! cards this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnnieFlashTheVeteran
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            attacking_if: None,
            counters_if: None,
            counters: &[],
            changed: &[],
        }))
        .only_if(&Condition::Cast(Objects::This))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::PERMANENT),
            mana_value_at_most(3),
            yours(),
        ]))),
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();
