// Generated from the card store by `just card header`: notes go below the end marker.
//! Fold into Aether {2}{U}{U}
//! Instant
//!
//! Counter target spell. If that spell is countered this way, its controller may put a creature
//! card from their hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROLLER: Players = controller_of(target());

pub static CARD: CardDef = Printed::FoldIntoAether
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            if_then(
                Condition::Did,
                &sequence(&[
                    may_choose_hidden(
                        CONTROLLER,
                        cards_in(Zone::Hand, &CONTROLLER, creature()),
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
