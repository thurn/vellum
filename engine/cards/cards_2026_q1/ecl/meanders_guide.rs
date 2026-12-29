// Generated from the card store by `just card header`: notes go below the end marker.
//! Meanders Guide {2}{W}
//! Creature — Merfolk Scout, 3/2
//!
//! Whenever this creature attacks, you may tap another untapped Merfolk you control. When you do,
//! return target creature card with mana value 3 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_UNTAPPED_MERFOLK: Objects = Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Merfolk),
    yours(),
    Filter::Not(&Filter::Tapped),
])));

pub static CARD: CardDef = Printed::MeandersGuide
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_choose(
                you(),
                OTHER_UNTAPPED_MERFOLK,
                Prompt::new(Purpose::Choose).most(1),
            ),
            Effect::Tap(those()),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .targeting(&[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), yours(), mana_value_at_most(3)]),
            )])
            .effect(&return_to_battlefield(target())),
    ])
    .card();
