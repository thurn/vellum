// Generated from the card store by `just card header`: notes go below the end marker.
//! Zealous Inquisitor {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! {1}{W}: The next 1 damage that would be dealt to this creature this turn is dealt to target
//! creature instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZealousInquisitor
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::creature())
        .effect(&redirect_next_from_this(1, target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THIS: &str = Card::ZealousInquisitor;
    const LIONS: &str = Card::SavannahLions;
    const SHOCK: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("One of a Shock's damage to this creature is dealt to the target")
            .interaction(&[SHOCK])
            .battlefield(P0, &[THIS, Card::Plains, Card::Plains])
            .battlefield(P1, &[Card::Mountain, LIONS])
            .hand(P1, &[SHOCK])
            .actions(&[
                ME.passes(),
                THEM.casts(SHOCK),
                THEM.targets(THIS),
                ME.activates(THIS, 0),
                ME.targets(LIONS),
                Resolve,
                Resolve,
                ME.controls(THIS, 1),
                THEM.has(Zone::Graveyard, LIONS, 1),
            ]),
        Scenario::new("Damage that can't be prevented is still redirected")
            .interaction(&[SHOCK, Card::SpiderPunk])
            .battlefield(P0, &[THIS, Card::Plains, Card::Plains])
            .battlefield(P1, &[Card::Mountain, Card::SpiderPunk, LIONS])
            .hand(P1, &[SHOCK])
            .actions(&[
                ME.passes(),
                THEM.casts(SHOCK),
                THEM.targets(THIS),
                ME.activates(THIS, 0),
                ME.targets(LIONS),
                Resolve,
                Resolve,
                ME.controls(THIS, 1),
                THEM.has(Zone::Graveyard, LIONS, 1),
            ]),
    ];
}
