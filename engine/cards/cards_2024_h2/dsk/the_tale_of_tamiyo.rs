// Generated from the card store by `just card header`: notes go below the end marker.
//! The Tale of Tamiyo {2}{U}
//! Legendary Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Mill two cards. If two cards that share a card type were milled this way, draw a
//! card and repeat this process.
//! IV — Exile any number of target instant, sorcery, and/or Tamiyo planeswalker cards from your
//! graveyard. Copy them. You may cast any number of the copies.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TAMIYO_PLANESWALKER: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Tamiyo),
    Filter::Types(Types::PLANESWALKER),
]);

static MILL_AND_REPEAT: Effect = Effect::Repeat {
    player: you(),
    body: &mill(you(), 2),
    stop: Stop::UnlessThen {
        condition: &Condition::ShareCardType(Objects::Those),
        then: &draw(you(), 1),
    },
};

pub static CARD: CardDef = Printed::TheTaleOfTamiyo
    .abilities(&[
        Ability::chapters::<1, 3>().effect(&MILL_AND_REPEAT),
        Ability::chapter(4)
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::INSTANT),
                        Filter::Types(Types::SORCERY),
                        TAMIYO_PLANESWALKER,
                    ]),
                    yours(),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                may_cast_any_number_of_copies(you(), those(), &CastTerms::PLAIN),
            ])),
    ])
    .card();
