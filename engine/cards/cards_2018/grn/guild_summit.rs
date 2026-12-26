// Generated from the card store by `just card header`: notes go below the end marker.
//! Guild Summit {2}{U}
//! Enchantment
//!
//! When this enchantment enters, you may tap any number of untapped Gates you control. Draw a card
//! for each Gate tapped this way.
//! Whenever a Gate you control enters, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Gate),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GuildSummit
    .abilities(&[
        when_enters(&sequence(&[
            sequence(&[
                choose_any_number(
                    you(),
                    cards_in(
                        Zone::Battlefield,
                        &you(),
                        Filter::All(&[
                            Filter::Subtype(Subtype::Gate),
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
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
