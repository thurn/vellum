// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline Immersion {3}{G}
//! Enchantment — Aura
//!
//! Enchant legendary creature
//! Enchanted creature has ward {2} and "{T}: Add five mana in any combination of colors. Spend this
//! mana only to cast spells."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPELLS_ONLY: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::LeylineImmersion
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0), Modification::grant(1)],
        }),
    ])
    .grants(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::mana_of(Cost::TAP, &[Term::each_of(ManaSet::any_color(1).colors, 5)])
            .spent_only(&SPELLS_ONLY),
    ])
    .card();
