// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurora Champion {2}{W}
//! Creature — Elf Warrior, 3/2
//!
//! Whenever this creature attacks, if your team controls another Warrior, tap target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHER_WARRIOR: Objects = Objects::Other(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Subtype(Subtype::Warrior), your_teams()]),
});

// The condition is an intervening "if": it is checked as the creature attacks and again as the
// ability resolves.
pub static CARD: CardDef = Printed::AuroraChampion
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&exists(&OTHER_WARRIOR))
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAMPION: &str = Card::AuroraChampion;
    const WARRIOR: &str = Card::ElvishWarrior;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Aurora Champion does not count an opponent's Warrior or itself")
                .battlefield(P0, &[CHAMPION])
                .battlefield(P1, &[WARRIOR])
                .actions(&[ME.attacks_with(CHAMPION), stack(0)]),
        ];
}
