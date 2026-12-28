// Generated from the card store by `just card header`: notes go below the end marker.
//! Eclipsed Realms
//! Land
//!
//! As this land enters, choose Elemental, Elf, Faerie, Giant, Goblin, Kithkin, Merfolk, or
//! Treefolk.
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a spell of the chosen type or
//! activate an ability of a source of the chosen type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TYPES: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Elemental),
    Filter::Subtype(Subtype::Elf),
    Filter::Subtype(Subtype::Faerie),
    Filter::Subtype(Subtype::Giant),
    Filter::Subtype(Subtype::Goblin),
    Filter::Subtype(Subtype::Kithkin),
    Filter::Subtype(Subtype::Merfolk),
    Filter::Subtype(Subtype::Treefolk),
]);

const OF_THE_TYPE: Filter = Filter::Chosen(ChosenKind::CreatureType);

/// A chosen value is read of a source only as a part of a [`Filter::All`].
const SOURCE_OF_THE_TYPE: Filter = Filter::All(&[OF_THE_TYPE]);

static FOR_THE_TYPE: ManaRestriction = ManaRestriction {
    cast: OF_THE_TYPE,
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&SOURCE_OF_THE_TYPE),
    rider: None,
};

pub static CARD: CardDef = Printed::EclipsedRealms
    .abilities(&[
        Ability::replacing(&Replacement::creature_type_from(&TYPES)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&FOR_THE_TYPE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REALMS: &str = Card::EclipsedRealms;

    pub const SCENARIOS: &[Scenario] = &[
        // Frozen Shade's ability costs {B}, which only the restricted mana could be.
        Scenario::new("Eclipsed Realms pays for a Goblin's ability and not for a Shade's")
            .interaction(&[Card::GoblinBalloonBrigade, Card::FrozenShade])
            .battlefield(P0, &[Card::GoblinBalloonBrigade, Card::FrozenShade])
            .hand(P0, &[REALMS])
            .actions(&[
                ME.plays(REALMS),
                ME.chooses_named("Goblin"),
                ME.can_activate(Card::FrozenShade, false),
                ME.activates(Card::GoblinBalloonBrigade, 0),
                ME.tapped(REALMS, 1),
                Resolve,
            ]),
        Scenario::new("Eclipsed Realms' colorless mana pays for a spell of any type")
            .interaction(&[Card::FrozenShade])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .hand(P0, &[REALMS, Card::FrozenShade])
            .actions(&[
                ME.plays(REALMS),
                ME.chooses_named("Elf"),
                ME.casts(Card::FrozenShade),
                ME.tapped(REALMS, 1),
                Resolve,
                ME.controls(Card::FrozenShade, 1),
            ]),
    ];
}
