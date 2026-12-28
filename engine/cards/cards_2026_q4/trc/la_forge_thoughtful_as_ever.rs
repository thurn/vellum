// Generated from the card store by `just card header`: notes go below the end marker.
//! La Forge, Thoughtful as Ever {3}{U}
//! Legendary Creature — Human Artificer, 2/4
//!
//! {T}: For each permanent you control that you've put a counter on this turn, create a 1/1 blue
//! Faerie creature token with flying.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

/// "Each permanent you control that you've put a counter on this turn", counted as the ability
/// resolves.
const COUNTERED: Amount = Amount::Count(&permanents(Filter::All(&[
    yours(),
    Filter::PutCounterOnThisTurn,
])));

pub static CARD: CardDef = Printed::LaForgeThoughtfulAsEver
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&create_tokens_arriving(
            you(),
            &FAERIE,
            COUNTERED,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&FAERIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LA_FORGE: &str = Card::LaForgeThoughtfulAsEver;

    pub const SCENARIOS: &[Scenario] = &[
        // The loyalty cost puts the counter this turn. The other creature had its counter before.
        Scenario::new("La Forge counts only the permanents you put a counter on this turn")
            .battlefield(P0, &[LA_FORGE, Prop::Planeswalker])
            .permanents(
                P0,
                &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.activates(Prop::Planeswalker, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::No),
                ME.activates(LA_FORGE, 0),
                Resolve,
                ME.controls(Token::FaerieToken.name, 1),
            ]),
    ];
}
