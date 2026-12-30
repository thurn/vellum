// Generated from the card store by `just card header`: notes go below the end marker.
//! Inniaz, the Gale Force {3}{U}{U}
//! Legendary Creature — Djinn, 4/4
//!
//! Flying
//! {2}{W/U}: Attacking creatures with flying get +1/+1 until end of turn. ({W/U} can be paid with
//! either {W} or {U}.)
//! Whenever three or more creatures you control with flying attack, each player gains control of a
//! nonland permanent of your choice controlled by the player to their right.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InniazTheGaleForce
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W/U}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Keywords(Keywords::FLYING),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[creature(), Filter::Keywords(Keywords::FLYING)]),
            Declared::at_least(3),
        ))
        .effect(&each_takes_from_right(Filter::Not(&Filter::Types(
            Types::LAND,
        )))),
    ])
    .wordings(&[Wording::of(1).says_yours_attack()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INNIAZ: &str = Card::InniazTheGaleForce;
    const CROW: &str = Card::StormCrow;

    pub const SCENARIOS: &[Scenario] = &[
        // P0's only nonland permanent to take is forced, and the lands are never offered.
        Scenario::new("two players exchange a permanent each, and a stolen attacker leaves combat")
            .battlefield(P0, &[INNIAZ, Prop::Flier, Prop::Flier, Card::Island])
            // Three lands let the new controller activate Inniaz, so the turn stays in combat.
            .battlefield(
                P1,
                &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(INNIAZ),
                ME.attacks_with(Prop::Flier),
                ME.attacks_with(Prop::Flier),
                stack(1),
                ME.tapped(INNIAZ, 1),
                Resolve,
                ME.picks(INNIAZ),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(INNIAZ, 0),
                THEM.controls(INNIAZ, 1),
                THEM.attacking(INNIAZ, 0),
                ME.attacking(INNIAZ, 0),
                ME.attacking(Prop::Flier, 2),
                THEM.tapped(INNIAZ, 1),
                ME.controls(Card::Island, 1),
                THEM.controls(Card::Island, 3),
            ]),
        Scenario::new("only two attackers with flying don't trigger it")
            .battlefield(P0, &[INNIAZ, Prop::Flier, Prop::Vanilla])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(INNIAZ),
                ME.attacks_with(Prop::Flier),
                ME.attacks_with(Prop::Vanilla),
                stack(0),
            ]),
        Scenario::new("an opponent with no nonland permanent still gains one, for good")
            .interaction(&[CROW])
            .battlefield(P0, &[INNIAZ, Prop::Flier, CROW])
            .battlefield(P1, &[Card::Island])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.attacks_with(INNIAZ),
                ME.attacks_with(Prop::Flier),
                ME.attacks_with(CROW),
                Resolve,
                ME.picks(CROW),
                THEM.controls(CROW, 1),
                ME.controls(CROW, 0),
                ME.controls(INNIAZ, 1),
                ME.controls(Prop::Flier, 1),
                ME.controls(Card::Island, 0),
                THEM.controls(Card::Island, 1),
                advance_to(2, TurnStep::Upkeep),
                THEM.controls(CROW, 1),
            ]),
        Scenario::new("the activated ability pumps only attacking creatures with flying")
            .battlefield(
                P0,
                &[
                    INNIAZ,
                    Prop::Flier,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Flier),
                ME.done_attacking(),
                ME.activates(INNIAZ, 0),
                Resolve,
                ME.pt(Prop::Flier, 4, 2),
                ME.pt(INNIAZ, 4, 4),
            ]),
        // P0 is right of P1, P1 of P2, and P2 of P0.
        Scenario::new("each of three players takes from the player to their right")
            .interaction(&[CROW])
            .seats(3)
            .battlefield(P0, &[INNIAZ, Prop::Flier, CROW])
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[Prop::GreenCreature])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .library(P2, &[Card::Island])
            .actions(&[
                ME.attacks_with(INNIAZ),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.attacks_with(Prop::Flier),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.attacks_with(CROW),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                Resolve,
                // P0's and P2's takes are forced, so only P1's is asked.
                ME.picks(CROW),
                ME.controls(Prop::GreenCreature, 1),
                Player(P1).controls(CROW, 1),
                Player(P2).controls(Prop::Vanilla, 1),
                ME.controls(INNIAZ, 1),
                ME.controls(Prop::Flier, 1),
            ]),
    ];
}
