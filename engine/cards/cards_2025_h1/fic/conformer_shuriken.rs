// Generated from the card store by `just card header`: notes go below the end marker.
//! Conformer Shuriken {2}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has "Whenever this creature attacks, tap target creature defending player
//! controls. If that creature has greater power than this creature, put a number of +1/+1 counters
//! on this creature equal to the difference."
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever this creature attacks, tap target creature defending player controls. If that creature
/// has greater power than this creature, put a number of +1/+1 counters on this creature equal to
/// the difference."
const ATTACKS_AND_LEARNS: Ability = Ability::triggered(&Trigger::ATTACKS)
    .target(&TargetSpec::creature().that_player_controls())
    .effect(&sequence(&[
        Effect::Tap(target()),
        if_then(
            Condition::Compare(
                Amount::Power(target()),
                Comparison::MoreThan,
                Amount::Power(Objects::This),
            ),
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Difference(&Amount::Power(target()), &Amount::Power(Objects::This)),
            },
        ),
    ]));

pub static CARD: CardDef = Printed::ConformerShuriken
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[ATTACKS_AND_LEARNS])
    .card();
