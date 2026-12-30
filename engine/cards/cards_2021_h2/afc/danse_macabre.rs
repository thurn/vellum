// Generated from the card store by `just card header`: notes go below the end marker.
//! Danse Macabre {3}{B}{B}
//! Sorcery
//!
//! Each player sacrifices a nontoken creature of their choice. Roll a d20 and add the toughness of
//! the creature you sacrificed this way.
//! 1—14 | Return a creature card put into a graveyard this way to the battlefield under your
//! control.
//! 15+ | Return up to two creature cards put into graveyards this way to the battlefield under your
//! control.
// End of the generated card header.

use crate::prelude::*;

const YOURS: Filter = Filter::Whose(&Players::You);

/// The creature cards among what the first instruction sacrificed.
const FALLEN: Objects = matching(&Objects::Sacrificed, Filter::Types(Types::CREATURE));

/// "Return a creature card put into a graveyard this way to the battlefield under your
/// control."
const ONE: &[Effect] = &[
    choose_cards(you(), FALLEN, 1),
    put_onto_battlefield(&onto_battlefield_under(those(), you())),
];

/// "Return up to two creature cards put into graveyards this way to the battlefield under
/// your control."
const TWO: &[Effect] = &[
    Effect::ChooseCards {
        player: Players::You,
        among: FALLEN,
        count: Amount::Fixed(2),
        limit: PickLimit::UpTo,
        prompt: Prompt::new(Purpose::Choose),
    },
    put_onto_battlefield(&onto_battlefield_under(those(), you())),
];

static DANSE: Effect = sequence(&[
    sacrifice_chosen(
        each_player(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Token),
        ]),
        1,
    ),
    Effect::roll_d_plus(
        20,
        Amount::Toughness(matching(&Objects::Sacrificed, YOURS)),
        &[Effect::result_table(&[row(1, 14, ONE), row_up(15, TWO)])],
    ),
]);

pub static CARD: CardDef = Printed::DanseMacabre
    .abilities(&[Ability::spell().effect(&DANSE)])
    .card();
