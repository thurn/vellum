// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartwood Crafter {G}
//! Creature — Elf Artificer, 1/1
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! {T}: Add {C}. This mana can't be spent to cast spells from your hand.
//!
//! Soul Tether {2}{R/G}
//! Sorcery
//!
//! Create a Heartwood token. (It's a red and green artifact with "{T}: Add {R} or {G}.")
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::HEARTWOOD;

static NOT_FROM_HAND: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::OUTSIDE_HAND,
    also: AlsoPays::Everything,
    rider: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::HeartwoodCrafterSoulTether,
    PrintedShape::HeartwoodCrafter,
    &[
        Printed::HeartwoodCrafter.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&NOT_FROM_HAND),
        ]),
        Printed::SoulTether.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &HEARTWOOD,
            1,
        ))]),
    ],
)
.creating(&[&HEARTWOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::HeartwoodCrafterSoulTether;
    const CRAFTER: &str = "Heartwood Crafter";
    const TETHER: &str = "Soul Tether";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Heartwood Crafter's mana helps cast Soul Tether from exile")
            .hand(P0, &[CARD_NAME])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(CRAFTER),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts_face(TETHER, FaceIx::BACK),
                Resolve,
                ME.tapped(CRAFTER, 1),
                ME.controls("Heartwood Token", 1),
            ]),
        Scenario::new("Heartwood Crafter's mana cannot cast a spell from hand")
            .hand(P0, &[Prop::Equipment])
            .battlefield(P0, &[CARD_NAME])
            .actions(&[ME.deciding(DecisionKind::Attacker, 2)]),
    ];
}
