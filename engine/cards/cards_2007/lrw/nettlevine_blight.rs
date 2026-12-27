// Generated from the card store by `just card header`: notes go below the end marker.
//! Nettlevine Blight {4}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature or land
//! Enchanted permanent has "At the beginning of your end step, sacrifice this permanent and attach
//! Nettlevine Blight to a creature or land you control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_LAND: Filter = Filter::Types(Types::CREATURE.union(Types::LAND));

/// "You" in the granted ability is the enchanted permanent's controller, who sacrifices it and
/// chooses the Aura's next host.
pub static CARD: CardDef = Printed::NettlevineBlight
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(CREATURE_OR_LAND)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            sacrifice(this()),
            choose(
                you(),
                permanents(Filter::All(&[CREATURE_OR_LAND, yours()])),
                Prompt::new(Purpose::AttachTo).most(1),
            ),
            attach(Objects::Granter, those()),
        ])),
    ])
    .card();
