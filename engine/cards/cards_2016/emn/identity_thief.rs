// Generated from the card store by `just card header`: notes go below the end marker.
//! Identity Thief {2}{U}{U}
//! Creature — Shapeshifter, 0/3
//!
//! Whenever this creature attacks, you may exile another target nontoken creature. If you do, this
//! creature becomes a copy of that creature until end of turn. Return the exiled card to the
//! battlefield under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdentityThief
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                may(you(), &exile(target())),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        become_copy(Objects::This, target(), Duration::EndOfTurn),
                        // Not "those", which now names the copy.
                        delay_with(1, Objects::ExiledThisWay),
                    ]),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
