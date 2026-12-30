// Generated from the card store by `just card header`: notes go below the end marker.
//! Stardew Valley
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}, Tap an untapped creature you control: Create a Food token.
//! {3}, {T}: Choose target permanent you control. Draw a card, then another player of your choice
//! may gain control of that permanent. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::StardewValley
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
            ],
        ))
        .effect(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::Whose(&Players::You)))
            .effect(&sequence(&[
                draw(you(), 1),
                // "Another player of your choice": any player but you, not only an opponent.
                choose_player_among(you(), &Filter::Whose(&Players::EachOther(&Players::You))),
                may(
                    Players::Chosen,
                    &modify(
                        target(),
                        &[Modification::ControlBy(&Players::Chosen)],
                        Duration::Indefinite,
                    ),
                ),
            ]))
            .as_a_sorcery(),
    ])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VALLEY: &str = Card::StardewValley;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the other player may gain control of the chosen permanent")
                .battlefield(P0, &[VALLEY, Card::Forest, Card::Forest, Card::Forest])
                .actions(&[
                    ME.activates(VALLEY, 2),
                    ME.targets(Card::Forest),
                    Resolve,
                    THEM.yes(),
                    THEM.controls(Card::Forest, 1),
                    ME.controls(Card::Forest, 2),
                ]),
        ];
}
