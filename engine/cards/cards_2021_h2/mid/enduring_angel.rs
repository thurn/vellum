// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Angel {2}{W}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying, double strike
//! You have hexproof.
//! If your life total would be reduced to 0 or less, instead transform this creature and your life
//! total becomes 3. Then if this creature didn't transform this way, you lose the game.
//!
//! Angelic Enforcer
//! Creature — Angel, */*
//!
//! Flying
//! You have hexproof.
//! Angelic Enforcer's power and toughness are each equal to your life total.
//! Whenever this creature attacks, double your life total.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Replaced;

const HEXPROOF: Ability = Ability::rule_change(&RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::HEXPROOF),
    when: When::AsUsual,
});

pub static CARD: CardDef = card_with_shape(
    Card::EnduringAngel,
    PrintedShape::EnduringAngel,
    &[
        Printed::EnduringAngel
            .keywords(Keywords::FLYING.union(Keywords::DOUBLE_STRIKE))
            .abilities(&[
                HEXPROOF,
                Ability::replacing(&Replacement {
                    replaces: Replaced::LifeReducedToZeroOrLess,
                    rewrite: Rewrite::TransformAndSetLifeOrLose(3),
                }),
            ]),
        Printed::AngelicEnforcer
            .keywords(Keywords::FLYING)
            .abilities(&[
                HEXPROOF,
                Ability::static_ability(&LayerSpec {
                    affected: this(),
                    condition: None,
                    modifications: &[pt_are(&Amount::Life(you()), &Amount::Life(you()))],
                }),
                whenever_attacks(&Effect::SetLife {
                    player: you(),
                    to: Amount::Times(2, &Amount::Life(you())),
                }),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANGEL: &str = Card::EnduringAngel;
    const ENFORCER: &str = Card::AngelicEnforcer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two attackers cause one lethal loss of life")
            .life(P1, 2)
            .battlefield(P0, &[Prop::Vanilla, Prop::GreenCreature])
            .battlefield(P1, &[ANGEL])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::GreenCreature),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(3),
                THEM.pt(ENFORCER, 3, 3),
            ]),
        Scenario::new("Lethal damage transforms the Angel and its attack doubles the new total")
            .interaction(&[Card::LightningBolt])
            .life(P0, 2)
            .battlefield(P0, &[ANGEL, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(ME),
                Resolve,
                ME.life(3),
                ME.pt(ENFORCER, 3, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ENFORCER),
                Resolve,
                ME.life(6),
                ME.pt(ENFORCER, 6, 6),
            ]),
    ];
}
