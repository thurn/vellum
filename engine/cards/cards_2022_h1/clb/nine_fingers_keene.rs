// Generated from the card store by `just card header`: notes go below the end marker.
//! Nine-Fingers Keene {1}{B}{G}{U}
//! Legendary Creature — Human Rogue, 4/4
//!
//! Menace
//! Ward—Pay 9 life.
//! Whenever Nine-Fingers Keene deals combat damage to a player, look at the top nine cards of your
//! library. You may put a Gate card from among them onto the battlefield. Then if you control nine
//! or more Gates, put the rest into your hand. Otherwise, put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NINE: Objects = top_of_library(&Players::You, 9);

const GATE: Filter = Filter::Subtype(Subtype::Gate);

pub static CARD: CardDef = Printed::NineFingersKeene
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(9)])),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            look_at(you(), NINE),
            may_choose(
                you(),
                matching(&NINE, GATE),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
            if_else(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[GATE, yours()]))),
                    Comparison::AtLeast,
                    Amount::Fixed(9),
                ),
                &return_to_hand(Objects::LookedAt),
                &put_into_library(Objects::LookedAt, LibraryPosition::BottomRandom),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KEENE: &str = Card::NineFingersKeene;
    const GATE: &str = Card::AzoriusGuildgate;

    const fn hits(name: &'static str, board: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .interaction(&[GATE])
            .battlefield(P0, board)
            .library(P0, &[GATE, Card::Island, Card::Swamp])
    }

    pub const SCENARIOS: &[Scenario] = &[
        hits(
            "the ninth Gate sends the rest to hand",
            &[KEENE, GATE, GATE, GATE, GATE, GATE, GATE, GATE, GATE],
        )
        .actions(&[
            ME.attacks_with(KEENE),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.yes(),
            ME.controls(GATE, 9),
            ME.has_cards(Zone::Hand, 2),
            ME.has_cards(Zone::Library, 0),
        ]),
        hits(
            "with eight Gates afterwards the rest stay in the library",
            &[KEENE, GATE, GATE, GATE, GATE, GATE, GATE, GATE],
        )
        .actions(&[
            ME.attacks_with(KEENE),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.yes(),
            ME.controls(GATE, 8),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Library, 2),
        ]),
        hits(
            "declining a Gate with nine already takes all nine",
            &[KEENE, GATE, GATE, GATE, GATE, GATE, GATE, GATE, GATE, GATE],
        )
        .actions(&[
            ME.attacks_with(KEENE),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.no(),
            ME.controls(GATE, 9),
            ME.has_cards(Zone::Hand, 3),
            ME.has_cards(Zone::Library, 0),
        ]),
    ];
}
