// Generated from the card store by `just card header`: notes go below the end marker.
//! Mark for Death {3}{R}
//! Sorcery
//!
//! Target creature an opponent controls blocks this turn if able. Untap that creature. Other
//! creatures that player controls can't block this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature an opponent controls blocks this turn if able."
static BLOCKS_THIS_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(target()),
    when: When::AsUsual,
};

/// "Other creatures that player controls can't block this turn."
static OTHERS_CANT_BLOCK: RuleChange = RuleChange {
    players: controller_of(target()),
    what: Governed::Block(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::OneOf(&target())),
        Filter::Whose(&Players::You),
    ]))),
    when: When::Never,
};

pub static CARD: CardDef = Printed::MarkForDeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            change_rule(&BLOCKS_THIS_TURN, Duration::EndOfTurn),
            Effect::Untap(target()),
            change_rule(&OTHERS_CANT_BLOCK, Duration::EndOfTurn),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MARK: &str = Card::MarkForDeath;
    const MOUNTAIN: &str = Card::Mountain;
    const ISLAND: &str = Card::Island;
    const SWAMP: &str = Card::Swamp;
    const MARKED: &str = Prop::GreenCreature;
    const OTHER: &str = Prop::Vanilla;
    const ATTACKER: &str = Prop::GreenWhiteCreature;
    const LATE: &str = Prop::FlashCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // "Other creatures that player controls can't block this turn" changes the rules of the
        // game, so it holds for a creature that arrives after it (see CR 611.2c).
        Scenario::new("The untapped target blocks, and a creature that arrives later can't")
            .battlefield(P0, &[ATTACKER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[MARK])
            .permanents(
                P1,
                &[Permanent::new(MARKED).tapped(), Permanent::new(OTHER)],
            )
            .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
            .hand(P1, &[LATE])
            .actions(&[
                ME.casts(MARK),
                ME.targets(MARKED),
                Resolve,
                THEM.tapped(MARKED, 0),
                // The opponent casts it at the beginning of combat.
                ME.passes(),
                THEM.casts(LATE),
                THEM.controls(LATE, 1),
                ME.attacks_with(ATTACKER),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                THEM.controls(MARKED, 0),
            ]),
        Scenario::new("The others still can't block once the target has left")
            .battlefield(
                P0,
                &[
                    ATTACKER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND,
                ],
            )
            .hand(P0, &[MARK, Prop::Removal])
            .battlefield(P1, &[MARKED, OTHER])
            .actions(&[
                ME.casts(MARK),
                ME.targets(MARKED),
                Resolve,
                ME.casts(Prop::Removal),
                ME.targets(MARKED),
                Resolve,
                THEM.controls(MARKED, 0),
                ME.passes(),
                ME.attacks_with(ATTACKER),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
                THEM.controls(OTHER, 1),
            ]),
    ];
}
