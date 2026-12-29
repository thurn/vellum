// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydro-Channeler {1}{U}
//! Creature — Merfolk Wizard, 1/3
//!
//! {T}: Add {U}. Spend this mana only to cast an instant or sorcery spell.
//! {1}, {T}: Add one mana of any color. Spend this mana only to cast an instant or sorcery spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSTANTS_AND_SORCERIES: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::HydroChanneler
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&INSTANTS_AND_SORCERIES),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        )
        .spent_only(&INSTANTS_AND_SORCERIES),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HYDRO: &str = Card::HydroChanneler;

    const fn can_cast(card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hydro-Channeler's blue mana casts an instant and no creature")
                .interaction(&[Card::Unsummon, Card::DelverOfSecrets])
                .battlefield(P0, &[HYDRO])
                .battlefield(P1, &[Prop::Vanilla])
                .hand(P0, &[Card::Unsummon, Card::DelverOfSecrets])
                .actions(&[
                    can_cast(Card::DelverOfSecrets, false),
                    ME.casts(Card::Unsummon),
                    ME.targets(Prop::Vanilla),
                    ME.tapped(HYDRO, 1),
                    Resolve,
                    THEM.has(Zone::Hand, Prop::Vanilla, 1),
                ]),
        ];
}
