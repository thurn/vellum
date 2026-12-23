// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysterio, Master of Illusion {3}{U}
//! Legendary Creature — Human Villain, 3/3
//!
//! When Mysterio enters, create a 3/3 blue Illusion Villain creature token for each nontoken
//! Villain you control. Exile those tokens when Mysterio leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static ILLUSION: CardDef = Token::IllusionVillainToken.card();

pub static CARD: CardDef = Printed::MysterioMasterOfIllusion
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens_arriving(
                you(),
                &ILLUSION,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Villain),
                    Filter::Not(&Filter::Token),
                    yours(),
                ]))),
                Arrival::NONE,
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::LEAVES.next()).effect(&exile(carried_object())),
    ])
    .card()
    .creating(&[&ILLUSION]);
