// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpentine Curve {3}{U}
//! Sorcery
//!
//! Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is one
//! plus the total number of instant and sorcery cards you own in exile and in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPELLS: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

const EXILED: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[Filter::Owned(&Players::You), SPELLS]),
};

const IN_GRAVEYARD: Objects = cards_in(Zone::Graveyard, &Players::You, SPELLS);

const TOTAL: Amount = Amount::Sum(&Amount::Count(&EXILED), &Amount::Count(&IN_GRAVEYARD));

static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::SerpentineCurve
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        create_tokens(you(), &FRACTAL, 1),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::Plus(1, &TOTAL),
        },
    ]))])
    .card()
    .creating(&[&FRACTAL]);
