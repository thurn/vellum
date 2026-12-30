// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Sculpt {1}{U}{U}
//! Instant
//!
//! Counter target spell. If you control a Wizard, add an amount of {C} equal to the amount of mana
//! spent to cast that spell at the beginning of your next main phase.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you control a Wizard", whatever else the permanent is.
static YOUR_WIZARD: Condition = exists(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Wizard),
    Filter::Whose(&Players::You),
])));

/// The Wizard is looked for as the spell resolves and never again, so losing it later doesn't
/// matter. A spell that can't be countered was still paid for, and its mana is added.
pub static CARD: CardDef =
    Printed::ManaSculpt
        .abilities(&[
            Ability::spell()
                .target(&TargetSpec::spell())
                .effect(&sequence(&[
                    counter(target()),
                    if_then(
                        YOUR_WIZARD,
                        &delay_carrying(1, Amount::Paid(PaidAmount::ManaSpent(target()))),
                    ),
                ])),
            Ability::triggered(&Trigger::main_phase(Players::You).next())
                .effect(&add_mana_of_kind(you(), ManaColor::Colorless, carried())),
        ])
        .wordings(&[Wording::of(1).says_time_last()])
        .card();
