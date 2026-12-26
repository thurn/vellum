// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri's Lithoforming {X}{R}{R}
//! Sorcery
//!
//! Sacrifice X lands. For each land sacrificed this way, draw a card. You may play X additional
//! lands this turn. Lands you control enter tapped this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICED: Objects = Objects::Sacrificed;

static EXTRA_LAND: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ExtraLandPlays(1),
    when: When::AsUsual,
};

static LANDS_ENTER_TAPPED: Replacement = Replacement::enter_tapped(&Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::NahirisLithoforming
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::SacrificeChosen {
            player: Players::You,
            filter: land(),
            count: Amount::X,
            distinct_types: Types::NONE,
            other: false,
        },
        Effect::Draw {
            player: Players::You,
            count: Amount::Count(&SACRIFICED),
        },
        Effect::Repeat {
            player: Players::You,
            body: &change_rule(&EXTRA_LAND, Duration::EndOfTurn),
            stop: Stop::Times(&Amount::X),
        },
        replace_until(&LANDS_ENTER_TAPPED, Duration::EndOfTurn),
    ]))])
    .card();
