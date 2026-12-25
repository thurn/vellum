// Generated from the card store by `just card header`: notes go below the end marker.
//! Sludge Monster {3}{U}{U}
//! Creature — Horror, 5/5
//!
//! Whenever this creature enters or attacks, put a slime counter on up to one other target
//! creature.
//! Non-Horror creatures with slime counters on them lose all abilities and have base power and
//! toughness 2/2.
// End of the generated card header.
// Provisional (unread 4f6349ff19d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = add_counters(target(), CounterKind::Slime, 1);

pub static CARD: CardDef = Printed::SludgeMonster
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Horror)),
                with_counter(CounterKind::Slime),
            ])),
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            ],
        }),
    ])
    .card();
