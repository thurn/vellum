// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Override {2}{W}{U}
//! Instant
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Create a 1/1 colorless Borg artifact creature token for each attacking creature.
//! • Draw a card for each attacking creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BORG: CardDef = Token::BorgToken.card();
const ATTACKERS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Attacking,
])));
pub static CARD: CardDef = Printed::CollectiveOverride
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &create_tokens_arriving(you(), &BORG, ATTACKERS, Arrival::NONE),
                &[],
            ),
            Mode::new(
                &Effect::Draw {
                    player: you(),
                    count: ATTACKERS,
                },
                &[],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
            max: 2,
            optional: true,
        }),
    )])
    .card()
    .creating(&[&BORG]);
