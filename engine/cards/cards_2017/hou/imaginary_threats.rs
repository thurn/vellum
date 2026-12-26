// Generated from the card store by `just card header`: notes go below the end marker.
//! Imaginary Threats {2}{U}{U}
//! Instant
//!
//! Creatures target opponent controls attack this turn if able. During that player's next untap
//! step, creatures they control don't untap.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImaginaryThreats
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: target_player(),
                        // "You" is the player the rule change is for, the target.
                        what: Governed::MustAttack(permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                Effect::Keyword(&KeywordEffect::NextTime(NextTime::KeepTapped(
                    target_player(),
                    Types::CREATURE,
                ))),
            ])),
        Ability::cycling(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THREATS: &str = Card::ImaginaryThreats;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the target's creatures attack, and none untaps in their next untap step")
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island; 4])
            .battlefield(P1, &[Prop::GreenCreature])
            .permanents(P1, &[Permanent::new(Prop::Vanilla).tapped()])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .hand(P0, &[THREATS])
            .actions(&[
                ME.casts(THREATS),
                // The one attacker and the one player to attack are the only answers.
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(18),
                advance_to(3, TurnStep::Upkeep),
                THEM.tapped(Prop::GreenCreature, 1),
                THEM.tapped(Prop::Vanilla, 1),
                advance_to(5, TurnStep::Upkeep),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
        Scenario::new("creatures of the player who casts it need not attack")
            .battlefield(P0, &[Card::Island; 4])
            .permanents(P0, &[Permanent::new(Prop::Vanilla)])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[THREATS])
            .actions(&[
                ME.casts(THREATS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];
}
