// Generated from the card store by `just card header`: notes go below the end marker.
//! Winterthorn Blessing {G}{U}
//! Sorcery
//!
//! Put a +1/+1 counter on up to one target creature you control. Tap up to one target creature you
//! don't control, and that creature doesn't untap during its controller's next untap step.
//! Flashback {1}{G}{U} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WinterthornBlessing
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::Tap(nth_target(1)),
            skip_next_untap(nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And]).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{G}{U}"),
        parts: &[],
    }])
    .card();
