// Generated from the card store by `just card header`: notes go below the end marker.
//! Choco, Seeker of Paradise {1}{G}{W}{U}
//! Legendary Creature — Bird, 3/5
//!
//! Whenever one or more Birds you control attack, look at that many cards from the top of your
//! library. You may put one of them into your hand. Then put any number of land cards from among
//! them onto the battlefield tapped and the rest into your graveyard.
//! Landfall — Whenever a land you control enters, Choco gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChocoSeekerOfParadise
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Bird),
            Declared::ANY,
        ))
        .effect(&Effect::Dig {
            player: you(),
            library: None,
            look: carried(),
            take: Taken::ChooseThen(
                &Choose {
                    count: 1,
                    up_to: true,
                    filter: Filter::Any,
                    to: PutTo::Hand { reveal: false },
                    different: None,
                },
                &Choose {
                    count: u8::MAX,
                    up_to: true,
                    filter: land(),
                    to: PutTo::Battlefield { tapped: true },
                    different: None,
                },
            ),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
