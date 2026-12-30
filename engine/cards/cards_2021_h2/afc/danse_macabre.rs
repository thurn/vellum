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
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Filter = Filter::Whose(&Players::You);

/// The creature cards among what the first instruction sacrificed.
const FALLEN: Objects = matching(
    &Objects::Sacrificed,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::InZone(Zone::Graveyard),
    ]),
);

/// "Return a creature card put into a graveyard this way to the battlefield under your
/// control."
const ONE: &[Effect] = &[
    choose(you(), FALLEN, Prompt::new(Purpose::Choose).most(1)),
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
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DANSE: &str = Card::DanseMacabre;
    const BEARS: &str = Card::GrizzlyBears;
    const COURSER: &str = Card::CentaurCourser;
    const WITH_BEARS: &[&str] = &[
        BEARS,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];
    const LANDS: &[&str] = &[
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // The stolen creature's toughness counts, and both cards are in the other player's
        // graveyard.
        Scenario::new("Danse Macabre adds the toughness of a borrowed creature it sacrificed")
            .interaction(&[Card::ControlMagic])
            .battlefield(P0, LANDS)
            .hand(P0, &[DANSE, Card::ControlMagic])
            .battlefield(P1, &[COURSER, BEARS])
            .rolls(&[12])
            .actions(&[
                ME.casts(Card::ControlMagic),
                ME.targets(COURSER),
                Resolve,
                ME.casts(DANSE),
                Resolve,
                ME.picks_up_to(COURSER),
                ME.picks_up_to(BEARS),
                ME.controls(COURSER, 1),
                ME.controls(BEARS, 1),
            ]),
        // Only the caster's creature adds to the roll: 12 and 2 is 14.
        Scenario::new("Danse Macabre returns one creature at 14, whatever the others sacrificed")
            .seats(3)
            .battlefield(P0, WITH_BEARS)
            .hand(P0, &[DANSE])
            .battlefield(P1, &[COURSER])
            .battlefield(P2, &[COURSER])
            .rolls(&[12])
            .actions(&[
                ME.casts(DANSE),
                Resolve,
                ME.picks(BEARS),
                ME.controls(BEARS, 1),
                ME.controls(COURSER, 0),
            ]),
        // Exiled instead, so no card was put into a graveyard to be returned.
        Scenario::new("Danse Macabre returns nothing that Rest in Peace exiled")
            .interaction(&[Card::RestInPeace])
            .battlefield(P0, WITH_BEARS)
            .hand(P0, &[DANSE])
            .battlefield(P1, &[Card::RestInPeace, COURSER])
            .rolls(&[20])
            .actions(&[ME.casts(DANSE), Resolve, ME.controls(BEARS, 0)]),
    ];
}
