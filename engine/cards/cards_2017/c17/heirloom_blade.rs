// Generated from the card store by `just card header`: notes go below the end marker.
//! Heirloom Blade {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+1.
//! Whenever equipped creature dies, you may reveal cards from the top of your library until you
//! reveal a creature card that shares a creature type with it. Put that card into your hand and the
//! rest on the bottom of your library in a random order.
//! Equip {1}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature card that shares a creature type with the creature that died.
const KIN: Filter = Filter::All(&[
    creature(),
    Filter::SharesCreatureTypeWithObjects(&Objects::TriggeredOn),
]);

pub static CARD: CardDef = Printed::HeirloomBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 1)],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::AttachedTo,
        ))
        .effect(&may(
            you(),
            &reveal_until_then(
                you(),
                KIN,
                &Revealed {
                    found: PutTo::Hand { reveal: false },
                    rest: LibraryRest::Bottom(LibraryOrder::Random),
                    matches: 1,
                },
            ),
        )),
        Ability::equip(mana("{1}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLADE: &str = Card::HeirloomBlade;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a library with no creature of a shared type gives no card")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[BLADE, BEARS, Card::Forest, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[Card::Island, Card::RagingGoblin])
            .actions(&[
                ME.activates(BLADE, 2),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("the first creature that shares a type with the dead one goes to hand")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[BLADE, BEARS, Card::Forest, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[Card::Island, BEARS, Card::RagingGoblin])
            .actions(&[
                ME.activates(BLADE, 2),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, BEARS, 1),
            ]),
        Scenario::new("a Clone that died is compared as the creature it was")
            .interaction(&[Card::Clone, Card::WrathOfGod])
            .battlefield(
                P0,
                &[
                    BLADE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[Card::Clone, Card::WrathOfGod])
            .library(P0, &[BEARS, Card::Island])
            .actions(&[
                ME.casts(Card::Clone),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.activates(BLADE, 2),
                Resolve,
                ME.casts(Card::WrathOfGod),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, BEARS, 1),
            ]),
    ];
}
