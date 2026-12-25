// Generated from the card store by `just card header`: notes go below the end marker.
//! Battery Bearer {2}{G}{U}
//! Creature — Human Artificer, 3/4
//!
//! Creatures you control have "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell."
//! Whenever you cast an artifact spell with mana value 6 or greater, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This mana can't be spent to cast a nonartifact spell."
static NOT_NONARTIFACT_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: vellum_card::ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: None,
};

const LARGE_ARTIFACT: Filter =
    Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_least(6)]);

pub static CARD: CardDef = Printed::BatteryBearer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, LARGE_ARTIFACT)).effect(&draw(you(), 1)),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))
        .spent_only(&NOT_NONARTIFACT_SPELLS)])
    .card();
