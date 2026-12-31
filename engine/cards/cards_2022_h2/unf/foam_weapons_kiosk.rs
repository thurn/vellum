// Generated from the card store by `just card header`: notes go below the end marker.
//! Foam Weapons Kiosk
//! Artifact — Attraction
//!
//! Visit — Put a +1/+1 counter on target creature you control. That creature gains vigilance until
//! end of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoamWeaponsKiosk
    .abilities(&[visit(&sequence(&[
        add_counters(target(), CounterKind::PlusOne, 1),
        modify(
            target(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        ),
    ]))
    .target(&TargetSpec::permanent(creature_you_control()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KIOSK: &str = Card::FoamWeaponsKiosk;
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Foam Weapons Kiosk counters a creature, which keeps it and gains vigilance",
    )
    .battlefield(P0, &[KIOSK, Prop::Vanilla, Prop::Flier])
    .visits(P0, 6)
    .actions(&[
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.pt(Prop::Vanilla, 3, 2),
        ME.pt(Prop::Flier, 3, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(Prop::Vanilla),
        ME.done_attacking(),
        ME.tapped(Prop::Vanilla, 0),
    ])];
}
