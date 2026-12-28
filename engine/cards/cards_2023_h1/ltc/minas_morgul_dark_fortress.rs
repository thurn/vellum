// Generated from the card store by `just card header`: notes go below the end marker.
//! Minas Morgul, Dark Fortress
//! Legendary Land
//!
//! Minas Morgul enters tapped.
//! {T}: Add {B}.
//! {3}{B}, {T}: Put a shadow counter on target creature. For as long as that creature has a shadow
//! counter on it, it's a Wraith in addition to its other types. (A creature with shadow can block
//! or be blocked by only creatures with shadow.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinasMorgulDarkFortress
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Shadow, 1),
                modify(
                    target(),
                    &[Modification::AddSubtype(Subtype::Wraith)],
                    Duration::WhileAffectedHas(CounterKind::Shadow),
                ),
            ])),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FORTRESS: &str = Card::MinasMorgulDarkFortress;
    const SWAMP: &str = Card::Swamp;
    const ATTACKER: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A creature with a shadow counter is a Wraith that a creature without shadow can't block",
    )
    .battlefield(P0, &[FORTRESS, SWAMP, SWAMP, SWAMP, SWAMP, ATTACKER])
    .battlefield(P1, &[Prop::GreenCreature])
    .actions(&[
        ME.activates(FORTRESS, 2),
        ME.targets(ATTACKER),
        Resolve,
        ME.counters(ATTACKER, CounterKind::Shadow, 1),
        ME.has_subtype(ATTACKER, Subtype::Wraith, true),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(ATTACKER),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
        ME.controls(ATTACKER, 1),
    ])];
}
