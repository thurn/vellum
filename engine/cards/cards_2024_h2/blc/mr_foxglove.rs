// Generated from the card store by `just card header`: notes go below the end marker.
//! Mr. Foxglove {2}{G}{W}{U}
//! Legendary Creature — Fox Rogue, 3/5
//!
//! Lifelink
//! Whenever Mr. Foxglove attacks, draw cards equal to the number of cards in defending player's
//! hand minus the number of cards in your hand. If you didn't draw cards this way, you may put a
//! creature card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MrFoxglove
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Difference(
                &Amount::Count(&hand_of(&Players::DefendingPlayer)),
                &Amount::Count(&hand_of(&Players::You)),
            ),
        },
        if_then(
            Condition::Not(&Condition::Did),
            &sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ]),
        ),
    ]))])
    .card();
