// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoldering Spires
//! Land
//!
//! This land enters tapped.
//! When this land enters, target creature can't block this turn.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread 215476bd6c07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmolderingSpires
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    /// The targeted creature is the only one that could block, so the attack goes through.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the targeted creature can't block when the land enters")
                .battlefield(P0, &[Prop::GreenCreature])
                .hand(P0, &[Card::SmolderingSpires])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.plays(Card::SmolderingSpires),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::GreenCreature),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(18),
                ]),
        ];
}
