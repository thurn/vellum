// Generated from the card store by `just card header`: notes go below the end marker.
//! Slime Against Humanity {2}{G}
//! Sorcery
//!
//! Create a 0/0 green Ooze creature token with trample. Put X +1/+1 counters on it, where X is two
//! plus the total number of cards you own in exile and in your graveyard that are Oozes or are
//! named Slime Against Humanity.
//! A deck can have any number of cards named Slime Against Humanity.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OOZE: CardDef = Token::OozeToken.keywords(Keywords::TRAMPLE).card();

/// "Oozes or are named Slime Against Humanity."
const SLIMES: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Ooze),
    Filter::Named("Slime Against Humanity"),
]);

const EXILED: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[Filter::Owned(&Players::You), SLIMES]),
};

const IN_GRAVEYARD: Objects = cards_in(Zone::Graveyard, &Players::You, SLIMES);

const TOTAL: Amount = Amount::Sum(&Amount::Count(&EXILED), &Amount::Count(&IN_GRAVEYARD));

pub static CARD: CardDef = Printed::SlimeAgainstHumanity
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &OOZE, 1),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::Plus(2, &TOTAL),
            },
        ])),
        Ability::ANY_NUMBER_IN_DECK,
    ])
    .card()
    .creating(&[&OOZE]);
