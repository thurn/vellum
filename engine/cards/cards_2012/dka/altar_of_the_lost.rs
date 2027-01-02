// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar of the Lost {3}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add two mana in any combination of colors. Spend this mana only to cast spells with
//! flashback from a graveyard.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FLASHBACK_FROM_A_GRAVEYARD: ManaRestriction = ManaRestriction {
    cast: Filter::HasFlashback,
    from: ZoneSet::GRAVEYARD,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::AltarOfTheLost
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(
            Cost::of(mana(""), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::White.index())
                    | (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index())
                    | (1 << ManaColor::Green.index()),
                2,
            )],
        )
        .spent_only(&FLASHBACK_FROM_A_GRAVEYARD),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALTAR: &str = Card::AltarOfTheLost;
    const PAY: &str = Card::ThinkTwice;

    /// P0 casts Think Twice for its flashback cost.
    const FLASHBACK: Action = Action::Cast {
        player: P0,
        card: PAY,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // Think Twice's flashback {2}{U} is paid with the Altar and one Island.
        Scenario::new("the Altar's mana pays a flashback cost from the graveyard")
            .interaction(&[PAY])
            .battlefield(P0, &[ALTAR, Card::Island])
            .graveyard(P0, &[PAY])
            .library(P0, &[Card::Forest; 2])
            .actions(&[FLASHBACK, Resolve, ME.has(Zone::Hand, Card::Forest, 1)]),
        // Snapcaster Mage gives Lightning Bolt flashback, paid with the Altar's mana alone.
        Scenario::new("the Altar's mana pays for a spell an effect gave flashback")
            .interaction(&[Card::SnapcasterMage, Card::LightningBolt])
            .battlefield(P0, &[ALTAR, Card::Island, Card::Island])
            .hand(P0, &[Card::SnapcasterMage])
            .graveyard(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::SnapcasterMage),
                Resolve,
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        // Snapcaster Mage gives Flame Jab flashback, and it is cast via retrace instead: the
        // Altar's mana pays for it, and it returns to the graveyard rather than being exiled.
        Scenario::new("the Altar's mana pays for a spell given flashback but cast via retrace")
            .interaction(&[Card::SnapcasterMage, Card::FlameJab])
            .battlefield(P0, &[ALTAR, Card::Island, Card::Island])
            .hand(P0, &[Card::SnapcasterMage, Card::Mountain])
            .graveyard(P0, &[Card::FlameJab])
            .actions(&[
                ME.casts(Card::SnapcasterMage),
                Resolve,
                Resolve,
                Action::Cast {
                    player: P0,
                    card: Card::FlameJab,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                ME.has(Zone::Graveyard, Card::FlameJab, 1),
            ]),
        // Think Twice in hand has flashback, but the Altar's mana cannot pay for it because it is
        // not cast from a graveyard.
        Scenario::new("the Altar's mana cannot pay for a spell with flashback cast from hand")
            .interaction(&[PAY])
            .battlefield(P0, &[ALTAR])
            .hand(P0, &[PAY])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, PAY, 1),
            ]),
    ];
}
