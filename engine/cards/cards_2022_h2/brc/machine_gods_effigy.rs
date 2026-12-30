// Generated from the card store by `just card header`: notes go below the end marker.
//! Machine God's Effigy {4}
//! Artifact
//!
//! You may have this artifact enter as a copy of any creature on the battlefield, except it's an
//! artifact and it has "{T}: Add {U}." (It's not a creature.)
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ADD_BLUE: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Blue));

/// The copy's only card type is artifact, and it keeps the copied creature's supertypes and
/// artifact subtypes. The mana ability is listed twice: the printed one is for an Effigy that copies
/// nothing, and the granted one is part of the copy's copiable values ([CR 707.9a]).
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
pub static CARD: CardDef = Printed::MachineGodsEffigy
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copy(
            &creature(),
            Some(ExceptIx::new(0)),
        )),
        ADD_BLUE,
    ])
    .grants(&[ADD_BLUE])
    .excepts(&[CopyException(&[
        CopyChange::SetCardTypes(Types::ARTIFACT),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EFFIGY: &str = Card::MachineGodsEffigy;
    const STEEL: &str = Card::SculptingSteel;
    /// A 4/4 creature that is still a planeswalker during its controller's turn.
    const GIDEON: &str = Card::GideonBlackblade;
    const ORRERY: &str = Card::VedalkenOrrery;
    /// A creature for {U}.
    const MEN: &str = Card::FlyingMen;
    const SAMBAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: "Because it isn't a planeswalker itself, it won't enter the battlefield with any
        // loyalty counters, but it also won't die because due to not having any."
        Scenario::new("the Effigy copies an animated planeswalker without loyalty counters")
            .interaction(&[GIDEON, ORRERY])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    ORRERY,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[EFFIGY])
            .battlefield(P1, &[GIDEON])
            .actions(&[
                THEM.passes(),
                ME.casts(EFFIGY),
                Resolve,
                ME.picks_up_to(GIDEON),
                ME.controls(GIDEON, 1),
                ME.creature(GIDEON, false),
                ME.counters(GIDEON, CounterKind::Loyalty, 0),
                THEM.creature(GIDEON, true),
            ]),
        // The Effigy is no creature, so Sculpting Steel may copy it as an artifact, with what its
        // exception set and gave.
        Scenario::new("a copy of the Effigy's copy is an artifact that adds blue mana")
            .interaction(&[STEEL, MEN])
            .battlefield(P0, &[Card::Island; 6])
            .hand(P0, &[EFFIGY, STEEL, MEN])
            .battlefield(P1, &[SAMBAR])
            .actions(&[
                ME.casts(EFFIGY),
                Resolve,
                ME.picks_up_to(SAMBAR),
                ME.creature(SAMBAR, false),
                ME.has_subtype(SAMBAR, Subtype::Elk, false),
                ME.casts(STEEL),
                Resolve,
                ME.picks_up_to(SAMBAR),
                ME.controls(SAMBAR, 2),
                ME.creature(SAMBAR, false),
                // Every Island is tapped, so only the second copy can pay for this.
                ME.casts(MEN),
                Resolve,
                ME.controls(MEN, 1),
                THEM.creature(SAMBAR, true),
            ]),
    ];
}
