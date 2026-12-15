// Generated from the card store by `just card header`: notes go below the end marker.
//! Alaborn Veteran {2}{W}
//! Creature — Human Knight, 2/2
//!
//! {T}: Target creature gets +2/+2 until end of turn. Activate only during your turn, before
//! attackers are declared.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlabornVeteran
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(
            &const {
                during(
                    Some(Players::You),
                    TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
                )
            },
        )
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VETERAN: &str = Card::AlabornVeteran;
    const ATTACKER: &str = Prop::Vanilla;
    const ASSAULT: &str = Card::RelentlessAssault;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Veteran pumps a creature before it attacks")
            .battlefield(P0, &[VETERAN, ATTACKER])
            .actions(&[
                ME.activates(VETERAN, 0),
                ME.targets(ATTACKER),
                Resolve,
                ME.tapped(VETERAN, 1),
                ME.pt(ATTACKER, 4, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ATTACKER),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(ATTACKER, 2, 1),
            ]),
        Scenario::new("The first declaration of attackers ends the Veteran's window")
            .interaction(&[ASSAULT])
            .hand(P0, &[ASSAULT])
            .battlefield(
                P0,
                &[
                    VETERAN,
                    ATTACKER,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.can_activate(VETERAN, true),
                ME.passes(),
                ME.attacks_with(ATTACKER),
                ME.done_attacking(),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.can_activate(VETERAN, false),
                advance_to(1, TurnStep::PostcombatMain),
                ME.can_activate(VETERAN, false),
                ME.casts(ASSAULT),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.tapped(VETERAN, 0),
                ME.can_activate(VETERAN, false),
            ]),
        Scenario::new("The Veteran cannot activate during the opponent's precombat main phase")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[VETERAN, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Prop::FlashCreature])
            .hand(P1, &[Prop::ColorlessCreature])
            .actions(&[
                THEM.casts(Prop::ColorlessCreature),
                stack(1),
                ME.can_activate(VETERAN, false),
            ]),
        Scenario::new("The Veteran cannot tap for its ability on the turn it enters")
            .hand(P0, &[VETERAN])
            .battlefield(P0, &[Card::Plains; 3])
            .actions(&[
                ME.casts(VETERAN),
                Resolve,
                ME.tapped(VETERAN, 0),
                ME.can_activate(VETERAN, false),
            ]),
    ];
}
