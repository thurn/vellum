// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Technomancer {3}{B}
//! Creature — Human Wizard, 2/4
//!
//! When this creature enters, you may sacrifice another creature you control. If you do, create a
//! number of Treasure tokens equal to that creature's power.
//! {2}{B}, Sacrifice X artifacts: Return target creature card with power X or less from your
//! graveyard to the battlefield. X can't be 0.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RuthlessTechnomancer
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &sacrifice_another(you(), creature_you_control())),
            if_then(
                Condition::Did,
                &create_tokens_arriving(
                    you(),
                    &TREASURE,
                    Amount::Power(Objects::Sacrificed),
                    Arrival::NONE,
                ),
            ),
        ])),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::sacrifice_x(Filter::Types(Types::ARTIFACT))],
        ))
        .x_not_zero()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
            Filter::stat(Stat::Power, Comparison::AtMost, StatValue::X),
        ])))
        .effect(&return_to_battlefield(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&TREASURE]);
