// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Helix {3}{G}{U}
//! Sorcery
//!
//! Return target permanent to its owner's hand. Return target permanent card from your graveyard to
//! your hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherHelix
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::Any),
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            return_to_hand(nth_target(1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HELIX: &str = Card::AetherHelix;
    const CRYPT: &str = Card::TormodsCrypt;
    const LANDS: &[&str] = &[
        Card::Forest,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];
    const CANNOT_CAST: Action = Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: HELIX,
        available: false,
    });

    const fn with_crypt(name: &'static str) -> Scenario {
        const ARTIFACT: &[Permanent] = &[Permanent::new(CRYPT)];
        Scenario::new(name)
            .interaction(&[CRYPT])
            .hand(P0, &[HELIX])
            .battlefield(P0, LANDS)
            .permanents(P0, ARTIFACT)
            .graveyard(P0, &[Prop::Vanilla])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Aether Helix needs a permanent card in its caster's own graveyard")
            .hand(P0, &[HELIX, Card::Plains])
            .battlefield(P0, LANDS)
            .graveyard(P0, &[Prop::Instant])
            .graveyard(P1, &[Prop::Vanilla])
            .actions(&[CANNOT_CAST]),
        Scenario::new(
            "Aether Helix cannot be cast on an empty battlefield with five mana floating",
        )
        .interaction(&[Card::LotusPetal, Card::Manamorphose, Card::DarkRitual])
        .battlefield(P0, &[Card::LotusPetal; 3])
        .hand(P0, &[HELIX, Card::Manamorphose, Card::DarkRitual])
        .library(P0, &[Card::Plains, Card::Island])
        .actions(&[
            ME.casts(Card::Manamorphose),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            ME.chooses_color(Colors::BLUE),
            ME.casts(Card::DarkRitual),
            Resolve,
            ME.has(Zone::Graveyard, Card::LotusPetal, 3),
            ME.mana(ManaColor::Black, 3),
            ME.mana(ManaColor::Green, 1),
            ME.mana(ManaColor::Blue, 1),
            CANNOT_CAST,
        ]),
        with_crypt("Aether Helix recovers a creature card after its target artifact is sacrificed")
            .actions(&[
                ME.casts(HELIX),
                ME.targets(CRYPT),
                ME.activates(CRYPT, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.has(Zone::Graveyard, CRYPT, 1),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        with_crypt("Aether Helix returns a land after its graveyard target is exiled").actions(&[
            ME.casts(HELIX),
            ME.targets(Card::Forest),
            ME.activates(CRYPT, 0),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Exile, Prop::Vanilla, 1),
            Resolve,
            ME.has(Zone::Hand, Card::Forest, 1),
            ME.has(Zone::Hand, Prop::Vanilla, 0),
        ]),
    ];
}
