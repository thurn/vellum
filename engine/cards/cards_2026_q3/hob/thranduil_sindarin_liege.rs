// Generated from the card store by `just card header`: notes go below the end marker.
//! Thranduil, Sindarin Liege {2}{G/U}{G/U}
//! Legendary Creature — Elf Noble, 2/3
//!
//! Other Elves you control get +1/+1.
//! Landfall — Whenever a land you control enters, create a 1/1 green Elf creature token.
//!
//! Silvan Rally {1}{G/U}{G/U}
//! Sorcery — Adventure
//!
//! Mill four cards, then put up to two land cards from among them into your hand. (Then exile this
//! card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PickLimit, Subject};

static ELF: CardDef = Token::ElfToken.card();

const LAND_YOU_CONTROL: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::ThranduilSindarinLiege,
    PrintedShape::ThranduilSindarinLiege,
    &[
        Printed::ThranduilSindarinLiege.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elf),
                    Filter::Whose(&Players::You),
                ]))),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(&LAND_YOU_CONTROL)
                .landfall()
                .effect(&create_tokens(you(), &ELF, 1)),
        ]),
        Printed::SilvanRally.abilities(&[Ability::spell().effect(&sequence(&[
            mill(you(), 4),
            Effect::ChooseCards {
                player: you(),
                among: Objects::Matching(&those(), Filter::Types(Types::LAND)),
                count: Amount::Fixed(2),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
            },
            return_to_hand(those()),
        ]))]),
    ],
)
.creating(&[&ELF]);
