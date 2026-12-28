// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle's Attendants {3}{W}
//! Creature — Human Soldier, 1/5
//!
//! {T}: All damage that would be dealt to target creature this turn by a source of your choice is
//! dealt to this creature instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OraclesAttendants
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&redirect_all_from_chosen_source(target(), this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THIS: &str = Card::OraclesAttendants;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const WURM: &str = Card::CrawWurm;
    const SHOCK: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A chosen spell's damage to the target is dealt to this creature")
            .interaction(&[SHOCK])
            .battlefield(P0, &[THIS, BEARS])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[SHOCK])
            .actions(&[
                ME.passes(),
                THEM.casts(SHOCK),
                THEM.targets(BEARS),
                ME.activates(THIS, 0),
                ME.targets(BEARS),
                Resolve,
                ME.picks(SHOCK),
                Resolve,
                ME.controls(BEARS, 1),
                ME.controls(THIS, 1),
            ]),
        // The Attendants have 5 toughness, and the Wurm deals 6 damage.
        Scenario::new("A chosen blocker's combat damage is dealt to this creature")
            .interaction(&[GIANT, WURM])
            .battlefield(P0, &[THIS, GIANT])
            .battlefield(P1, &[WURM])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.activates(THIS, 0),
                ME.targets(GIANT),
                Resolve,
                ME.picks(WURM),
                ME.attacks_with(GIANT),
                THEM.chooses(DecisionKind::Blocker, WURM),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(GIANT, 1),
                ME.has(Zone::Graveyard, THIS, 1),
            ]),
        Scenario::new("Damage that can't be prevented is still redirected")
            .interaction(&[SHOCK, Card::SpiderPunk])
            .battlefield(P0, &[THIS, BEARS])
            .battlefield(P1, &[Card::Mountain, Card::SpiderPunk])
            .hand(P1, &[SHOCK])
            .actions(&[
                ME.passes(),
                THEM.casts(SHOCK),
                THEM.targets(BEARS),
                ME.activates(THIS, 0),
                ME.targets(BEARS),
                Resolve,
                ME.picks(SHOCK),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
    ];
}
