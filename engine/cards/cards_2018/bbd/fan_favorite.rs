// Generated from the card store by `just card header`: notes go below the end marker.
//! Fan Favorite {3}{B}
//! Creature — Human Rogue, 2/2
//!
//! Assist (Another player can pay up to {3} of this spell's cost.)
//! {2}: This creature gets +1/+1 until end of turn. Any player may activate this ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FanFavorite
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))
        .any_player()])
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FAN: &str = Card::FanFavorite;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("another player helps cast Fan Favorite and then pumps it")
                .hand(P0, &[FAN])
                .battlefield(P0, &[SWAMP])
                .library(P1, &[SWAMP; 2])
                .battlefield(P1, &[SWAMP; 5])
                .actions(&[
                    ME.casts(FAN),
                    THEM.chooses_number(3),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.activates(FAN, 0),
                    THEM.tapped(SWAMP, 2),
                    Resolve,
                    ME.pt(FAN, 3, 3),
                ]),
        ];
}
