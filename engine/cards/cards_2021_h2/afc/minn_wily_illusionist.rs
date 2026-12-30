// Generated from the card store by `just card header`: notes go below the end marker.
//! Minn, Wily Illusionist {1}{U}{U}
//! Legendary Creature — Gnome Wizard, 1/3
//!
//! Whenever you draw your second card each turn, create a 1/1 blue Illusion creature token with
//! "This token gets +1/+0 for each other Illusion you control."
//! Whenever an Illusion you control dies, you may put a permanent card with mana value less than or
//! equal to that creature's power from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ILLUSION: CardDef = Token::IllusionToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Illusion),
                Filter::Whose(&Players::You),
            ])))),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();

const ILLUSION_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Illusion),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef =
    Printed::MinnWilyIllusionist
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &ILLUSION, 1)),
            Ability::triggered(&ILLUSION_DIES).effect(&sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            Filter::stat(
                                Stat::ManaValue,
                                Comparison::AtMost,
                                StatValue::Amount(&Amount::Power(Objects::TriggeredOn)),
                            ),
                        ]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
        ])
        .card()
        .creating(&[&ILLUSION]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
