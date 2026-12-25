// Generated from the card store by `just card header`: notes go below the end marker.
//! Minas Tirith Garrison {3}{U}
//! Creature — Human Soldier, */5
//!
//! Minas Tirith Garrison's power is equal to the number of cards in your hand.
//! Whenever this creature attacks, you may tap any number of untapped Humans you control. Draw a
//! card for each Human tapped this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinasTirithGarrison
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&hand_of(&Players::You)))],
        }),
        whenever_attacks(&sequence(&[
            sequence(&[
                choose_any_number(
                    you(),
                    cards_in(
                        Zone::Battlefield,
                        &you(),
                        Filter::All(&[
                            Filter::Subtype(Subtype::Human),
                            Filter::Not(&Filter::Tapped),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose),
                ),
                Effect::Tap(those()),
            ]),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();
