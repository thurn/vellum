// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall of Echoes
//! Land
//!
//! {T}: Add {C}.
//! {5}: This land becomes a copy of target creature you control until end of turn. The "legend
//! rule" doesn't apply to permanents you control this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The 'legend rule' doesn't apply to permanents you control."
const NO_LEGEND_RULE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LegendRule(permanents(yours())),
    when: When::Never,
};

pub static CARD: CardDef = Printed::HallOfEchoes
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{5}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
            ))
            .effect(&sequence(&[
                become_copy(this(), target(), Duration::EndOfTurn),
                change_rule(&NO_LEGEND_RULE, Duration::EndOfTurn),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::HallOfEchoes;
    const LEGEND: &str = Card::IsamaruHoundOfKonda;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        // See CR 611.2c: the effect is about whatever permanents its controller has while it lasts,
        // the legend that enters after it began among them. In the cleanup step the land is itself
        // again as the legend rule begins to apply, so only the two real legends are left to choose
        // between.
        Scenario::setup()
            .titled("the legend rule spares a copied legend and one cast later, until cleanup")
            .interaction(&[LEGEND])
            .battlefield(
                P0,
                &[SELF, LEGEND, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
            )
            .hand(P0, &[LEGEND])
            .library(P1, &[PLAINS, PLAINS])
            .actions(&[
                ME.activates(SELF, 1),
                Resolve,
                ME.controls(LEGEND, 2),
                ME.casts(LEGEND),
                Resolve,
                ME.controls(LEGEND, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                ME.picks(LEGEND),
                advance_to(2, TurnStep::Upkeep),
                ME.controls(LEGEND, 1),
                ME.controls(SELF, 1),
                ME.has(Zone::Graveyard, LEGEND, 1),
            ]),
    ];
}
