// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Deflection {X}{W}
//! Instant
//!
//! Prevent the next X damage that would be dealt to you and/or permanents you control this turn. If
//! damage is prevented this way, Divine Deflection deals that much damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineDeflection
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_amount_to_yours_then(&Amount::X, 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&deals_prevented_damage_to_target()),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THIS: &str = Card::DivineDeflection;
    const BEARS: &str = Card::GrizzlyBears;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        // Two damage is dealt to the player and to their creature, and the shield of 3 can't prevent
        // it all.
        Scenario::new("The caster saves their creature from an Earthquake and is dealt 1")
            .interaction(&[Card::Earthquake])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, BEARS])
            .hand(P0, &[THIS])
            .battlefield(P1, &[Card::Mountain; 3])
            .hand(P1, &[Card::Earthquake])
            .actions(&[
                THEM.casts(Card::Earthquake),
                THEM.x(2),
                ME.casts(THIS),
                ME.x(3),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                ME.chooses_number(2),
                ME.controls(BEARS, 1),
                ME.life(19),
                THEM.life(15),
            ]),
    ];
}
