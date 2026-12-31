// Generated from the card store by `just card header`: notes go below the end marker.
//! Paliano, the High City
//! Legendary Land
//!
//! Reveal this card as you draft it. The player to your right chooses a color, you choose another
//! color, then the player to your left chooses a third color.
//! {T}: Add one mana of any color chosen as you drafted cards named Paliano, the High City.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PalianoTheHighCity
    .abilities(&[
        Ability::drafting(&Drafting::RevealAndChooseColors),
        Ability::mana_of(
            Cost::TAP,
            &[Term {
                kinds: Kinds::ColorsNotedInDraft(Card::PalianoTheHighCity),
                amount: Amount::Fixed(1),
                uniform: false,
            }],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PALIANO: &str = Card::PalianoTheHighCity;
    const BOLT: &str = Card::LightningBolt;

    const fn noted(colors: Colors) -> DraftNotes {
        DraftNotes {
            card: Card::PalianoTheHighCity,
            colors,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Without a draft, Paliano adds no mana")
            .interaction(&[BOLT])
            .hand(P0, &[BOLT, Card::Forest])
            .battlefield(P0, &[PALIANO])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: BOLT,
                available: false,
            })]),
        Scenario::new("It adds a color its controller noted")
            .interaction(&[BOLT])
            .noted_draft(P0, &[noted(Colors::RED)])
            .hand(P0, &[BOLT])
            .battlefield(P0, &[PALIANO])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("A stolen Paliano adds its new controller's noted color")
            .interaction(&[BOLT, Card::Confiscate])
            .noted_draft(P0, &[noted(Colors::RED)])
            .noted_draft(P1, &[noted(Colors::GREEN)])
            .hand(P0, &[Card::Confiscate, BOLT])
            .battlefield(P0, &[Card::Island; 6])
            .battlefield(P1, &[PALIANO])
            .actions(&[
                ME.casts(Card::Confiscate),
                ME.targets(PALIANO),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
    ];
}
