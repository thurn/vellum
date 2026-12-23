// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultima, Origin of Oblivion {5}
//! Legendary Creature — God, 4/4
//!
//! Flying
//! Whenever Ultima attacks, put a blight counter on target land. For as long as that land has a
//! blight counter on it, it loses all land types and abilities and has "{T}: Add {C}."
//! Whenever you tap a land for {C}, add an additional {C}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "{T}: Add {C}.", which the blighted land has.
const COLORLESS: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless));

pub static CARD: CardDef = Printed::UltimaOriginOfOblivion
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::permanent(land()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Blight, 1),
                modify(
                    target(),
                    &[
                        Modification::LoseLandTypes,
                        Modification::LoseAllAbilities,
                        Modification::grant(0),
                    ],
                    Duration::WhileAffectedHas(CounterKind::Blight),
                ),
            ])),
        Ability::mana_change(&ManaChange::Adds {
            tapped: Tapped::Your(land()),
            added: Added::Of(ManaSet::one(ManaColor::Colorless)),
            produced: Some(ManaColor::Colorless),
        }),
    ])
    .grants(&[COLORLESS])
    .card();
