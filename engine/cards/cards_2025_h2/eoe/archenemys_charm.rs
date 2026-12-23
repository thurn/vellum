// Generated from the card store by `just card header`: notes go below the end marker.
//! Archenemy's Charm {B}{B}{B}
//! Instant
//!
//! Choose one —
//! • Exile target creature or planeswalker.
//! • Return one or two target creature and/or planeswalker cards from your graveyard to your hand.
//! • Put two +1/+1 counters on target creature you control. It gains lifelink until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchenemysCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &exile(target()),
            &[TargetSpec::permanent(Filter::Types(
                Types::CREATURE.union(Types::PLANESWALKER),
            ))],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                    yours(),
                ]),
            )
            .range(1, 2)],
        ),
        Mode::new(
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 2),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
            ]),
            &[TargetSpec::permanent(creature_you_control())],
        ),
    ]))])
    .card();
