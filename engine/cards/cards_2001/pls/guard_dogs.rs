// Generated from the card store by `just card header`: notes go below the end marker.
//! Guard Dogs {3}{W}
//! Creature — Dog, 2/2
//!
//! {2}{W}, {T}: Choose a permanent you control. Prevent all combat damage target creature would
//! deal this turn if it shares a color with that permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardDogs
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Battlefield, &you(), Filter::Any),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                if_then(
                    Condition::Is(target(), Filter::SharesColorWithObjects(&Objects::Those)),
                    &prevent_damage(
                        Recipients::Permanents(target()),
                        Prevention::All,
                        None,
                        PreventSide::By,
                        true,
                    ),
                ),
            ])),
    ])
    .card();
