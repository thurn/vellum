// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclonus, the Saboteur {2}{U}{B}
//! Legendary Artifact Creature — Robot, 2/5
//!
//! More Than Meets the Eye {5}{U}{B} (You may cast this card converted for {5}{U}{B}.)
//! Flying
//! Whenever Cyclonus deals combat damage to a player, it connives. Then if Cyclonus's power is 5 or
//! greater, convert it. (To have a creature connive, draw a card, then discard a card. If you
//! discarded a nonland card, put a +1/+1 counter on that creature.)
//!
//! Cyclonus, Cybertronian Fighter
//! Legendary Artifact — Vehicle, 5/5
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Flying
//! Whenever Cyclonus deals combat damage to a player, convert it. If you do, there is an additional
//! beginning phase after this phase. (The beginning phase includes the untap, upkeep, and draw
//! steps.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

/// "Convert it."
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));
const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{5}{U}{B}"))];

pub static CARD: CardDef = card_with_shape(
    Card::CyclonusTheSaboteur,
    PrintedShape::CyclonusTheSaboteur,
    &[
        Printed::CyclonusTheSaboteur
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
                    Effect::Keyword(&KeywordEffect::Connive {
                        objects: this(),
                        count: Amount::Fixed(1),
                    }),
                    if_then(
                        Condition::Compare(
                            Amount::Power(Objects::This),
                            Comparison::AtLeast,
                            Amount::Fixed(5),
                        ),
                        &CONVERT,
                    ),
                ])),
            ])
            .wordings(&[Wording::of(0)
                .refers(&[(2, Reference::Name)])
                .joined(&[Join::StopThen])]),
        Printed::CyclonusCybertronianFighter
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::living_metal(),
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
                    CONVERT,
                    if_then(
                        Condition::Did,
                        &Effect::Turn(TurnEffect::AdditionalPhases {
                            after: TurnPhase::Combat,
                            phases: &[TurnPhase::Beginning],
                            only: None,
                        }),
                    ),
                ])),
            ])
            .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SABOTEUR: &str = Card::CyclonusTheSaboteur;
    const FIGHTER: &str = "Cyclonus, Cybertronian Fighter";
    const RESONATOR: &str = Card::StrionicResonator;

    const FRONT: Permanent = Permanent::new(SABOTEUR);
    const BACK: Permanent = Permanent::new(SABOTEUR).transformed();

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cyclonus connives and stays unconverted below power 5")
            .permanents(P0, &[FRONT])
            .library(P0, &[Prop::Vanilla, Card::Plains, Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SABOTEUR),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.counters(SABOTEUR, CounterKind::PlusOne, 1),
                ME.pt(SABOTEUR, 3, 6),
                ME.controls(SABOTEUR, 1),
            ]),
        // Its power is 4 as the ability is put on the stack, and 5 after conniving.
        Scenario::new("Cyclonus converts when conniving brings its power to 5")
            .permanents(P0, &[FRONT.counters(CounterKind::PlusOne, 2)])
            .library(P0, &[Prop::Vanilla, Card::Plains, Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SABOTEUR),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.controls(FIGHTER, 1),
                ME.pt(FIGHTER, 8, 8),
                THEM.life(16),
            ]),
        Scenario::new("Cyclonus converting adds a beginning phase that untaps it and draws")
            .at(3, P0, TurnStep::PrecombatMain)
            .permanents(P0, &[BACK])
            .library(P0, &[Card::Plains; 3])
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FIGHTER),
                advance_to(3, TurnStep::CombatDamage),
                Resolve,
                ME.controls(SABOTEUR, 1),
                ME.tapped(SABOTEUR, 1),
                advance_to(3, TurnStep::PostcombatMain),
                ME.tapped(SABOTEUR, 0),
                ME.has_cards(Zone::Hand, 1),
            ]),
        // The copy converts it. The ability itself then can't (CR 701.28f), so it adds no
        // second phase.
        Scenario::new("a Cyclonus that fails to convert adds no beginning phase")
            .at(3, P0, TurnStep::PrecombatMain)
            .interaction(&[RESONATOR])
            .permanents(P0, &[BACK])
            .battlefield(P0, &[RESONATOR, Card::Island, Card::Island])
            .library(P0, &[Card::Plains; 4])
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FIGHTER),
                advance_to(3, TurnStep::CombatDamage),
                ME.activates(RESONATOR, 0),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(SABOTEUR, 1),
                advance_to(3, TurnStep::PostcombatMain),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("a stolen Cyclonus adds the beginning phase to its new controller's turn")
            .at(3, P0, TurnStep::PrecombatMain)
            .interaction(&[Card::Hijack])
            .hand(P0, &[Card::Hijack])
            .battlefield(P0, &[Card::Mountain; 3])
            .permanents(P1, &[BACK])
            .library(P0, &[Card::Plains; 3])
            .actions(&[
                ME.casts(Card::Hijack),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FIGHTER),
                advance_to(3, TurnStep::CombatDamage),
                Resolve,
                advance_to(3, TurnStep::PostcombatMain),
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("Cyclonus cast converted is a flying Vehicle")
            .hand(P0, &[SABOTEUR])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SABOTEUR,
                    face: FaceIx::BACK,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.controls(FIGHTER, 1),
                ME.pt(FIGHTER, 5, 5),
            ]),
    ];
}
