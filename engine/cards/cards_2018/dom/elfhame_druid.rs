// Generated from the card store by `just card header`: notes go below the end marker.
//! Elfhame Druid {1}{G}
//! Creature — Elf Druid, 0/2
//!
//! {T}: Add {G}.
//! {T}: Add {G}{G}. Spend this mana only to cast kicked spells.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElfhameDruid
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2)).spent_only(&ManaRestriction {
            cast: Filter::WasKicked,
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRUID: &str = Card::ElfhameDruid;

    pub const SCENARIOS: &[Scenario] = &[
        // Two Druids' restricted {G}{G} pay all of a kicked Gift of Growth, its base cost too.
        Scenario::new("Elfhame Druid's two mana pays for a kicked spell")
            .interaction(&[Card::GiftOfGrowth])
            .battlefield(P0, &[DRUID, DRUID])
            .hand(P0, &[Card::GiftOfGrowth])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: Card::GiftOfGrowth,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.tapped(DRUID, 2),
                Resolve,
                ME.has(Zone::Graveyard, Card::GiftOfGrowth, 1),
            ]),
        // Without its kicker the spell costs {1}{G}, which the one plain {G} can't pay.
        Scenario::new("Elfhame Druid's two mana does not pay for an unkicked spell")
            .interaction(&[Card::GiftOfGrowth, Card::MoxAmber])
            .battlefield(P0, &[DRUID])
            // The Mox costs nothing, so the player has something to do and is given priority.
            .hand(P0, &[Card::GiftOfGrowth, Card::MoxAmber])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: "Gift of Growth",
                available: false,
            })]),
    ];
}
