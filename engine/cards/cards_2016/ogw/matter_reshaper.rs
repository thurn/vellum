// Generated from the card store by `just card header`: notes go below the end marker.
//! Matter Reshaper {2}{C}
//! Creature — Eldrazi, 3/2
//!
//! ({C} represents colorless mana.)
//! When this creature dies, reveal the top card of your library. You may put that card onto the
//! battlefield if it's a permanent card with mana value 3 or less. Otherwise, put that card into
//! your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PERMANENT_MV_3_OR_LESS: Filter =
    Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most(3)]);

static REVEALED_TOP: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::MayEnterMatchingElseHand(&PERMANENT_MV_3_OR_LESS),
    different: None,
};

pub static CARD: CardDef = Printed::MatterReshaper
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&Effect::Dig {
        player: Players::You,
        library: None,
        look: Amount::Fixed(1),
        take: Taken::ChooseRevealed(&REVEALED_TOP),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Hand,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESHAPER: &str = Card::MatterReshaper;

    const DIES_SETUP: Scenario = Scenario::setup()
        .interaction(&[Card::Murder])
        .battlefield(P0, &[RESHAPER])
        .hand(P1, &[Card::Murder])
        .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp]);

    pub const SCENARIOS: &[Scenario] = &[
        DIES_SETUP
            .library(P0, &[Prop::Vanilla])
            .titled("Matter Reshaper puts a permanent card with mana value 3 or less onto the battlefield")
            .actions(&[
                THEM.casts(Card::Murder),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(Prop::Vanilla, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        DIES_SETUP
            .library(P0, &[Prop::Vanilla])
            .titled("Matter Reshaper puts a declined permanent card into its owner's hand")
            .actions(&[
                THEM.casts(Card::Murder),
                Resolve,
                Resolve,
                ME.no(),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.controls(Prop::Vanilla, 0),
            ]),
        DIES_SETUP
            .library(P0, &[Card::Forest])
            .titled("Matter Reshaper puts a land card onto the battlefield")
            .actions(&[
                THEM.casts(Card::Murder),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(Card::Forest, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        DIES_SETUP
            .library(P0, &[Prop::Instant])
            .titled("Matter Reshaper puts a nonpermanent card into its owner's hand")
            .actions(&[
                THEM.casts(Card::Murder),
                Resolve,
                ME.has(Zone::Hand, Prop::Instant, 1),
            ]),
        DIES_SETUP
            .library(P0, &[Card::AirElemental])
            .titled("Matter Reshaper puts a permanent card with mana value over 3 into its owner's hand")
            .actions(&[
                THEM.casts(Card::Murder),
                Resolve,
                ME.has(Zone::Hand, Card::AirElemental, 1),
            ]),
        // An Aura with no legal recipient stays in the library when put onto the battlefield
        // (CR 303.4g) and must then go to its owner's hand. Both XMage (`MatterReshaperEffect.apply`
        // returns `true` after `moveCards` without checking) and Forge (`SVar:TrigDig` leaves the
        // Aura in the library) get that case wrong, so it is tested in `vellum_rules_tests`.
        Scenario::new("Matter Reshaper does nothing with an empty library")
            .interaction(&[Card::Murder])
            .battlefield(P0, &[RESHAPER])
            .hand(P1, &[Card::Murder])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                THEM.casts(Card::Murder),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
