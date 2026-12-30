// Generated from the card store by `just card header`: notes go below the end marker.
//! Contractual Safeguard {2}{W}
//! Instant
//!
//! Addendum — If you cast this spell during your main phase, put a shield counter on a creature you
//! control. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
//! Choose a kind of counter on a creature you control. Put a counter of that kind on each other
//! creature you control.
// End of the generated card header.

use crate::prelude::*;

const ADDENDUM: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

const YOURS: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::ContractualSafeguard
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            ADDENDUM,
            &sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                add_counters(those(), CounterKind::Shield, 1),
            ]),
        ),
        put_chosen_kind_on_others(YOURS, YOURS),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Addendum")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
