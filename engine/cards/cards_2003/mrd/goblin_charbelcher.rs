// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Charbelcher {4}
//! Artifact
//!
//! {3}, {T}: Reveal cards from the top of your library until you reveal a land card. This artifact
//! deals damage equal to the number of nonland cards revealed this way to any target. If the
//! revealed land card was a Mountain, this artifact deals double that damage instead. Put the
//! revealed cards on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of nonland cards revealed this way".
const NONLAND_REVEALED: Amount = Amount::Count(&matching(
    &Objects::Those,
    Filter::Not(&Filter::Types(Types::LAND)),
));

pub static CARD: CardDef = Printed::GoblinCharbelcher
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                reveal_until(you(), Filter::Types(Types::LAND)),
                if_else(
                    Condition::Is(Objects::LastOfThose, Filter::Subtype(Subtype::Mountain)),
                    &Effect::DealDamage {
                        to: Recipients::target(vellum_card::SpecIx::new(0)),
                        amount: Amount::Times(2, &NONLAND_REVEALED),
                    },
                    &Effect::DealDamage {
                        to: Recipients::target(vellum_card::SpecIx::new(0)),
                        amount: NONLAND_REVEALED,
                    },
                ),
                put_into_library(Objects::LookedAt, LibraryPosition::BottomAnyOrder),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BELCHER: &str = Card::GoblinCharbelcher;

    const fn reveals(title: &'static str) -> Scenario {
        Scenario::new(title).battlefield(P0, &[BELCHER, Card::Island, Card::Island, Card::Island])
    }

    pub const SCENARIOS: &[Scenario] = &[
        reveals("Goblin Charbelcher deals double damage for a Mountain")
            .library(P0, &[Prop::Vanilla, Card::Mountain, Card::Island])
            .actions(&[
                ME.activates(BELCHER, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(Card::Mountain),
                THEM.life(18),
                ME.has(Zone::Library, Card::Mountain, 1),
                ME.has(Zone::Library, Prop::Vanilla, 1),
            ]),
        reveals("Goblin Charbelcher counts the nonland cards above another land")
            .library(
                P0,
                &[Prop::Vanilla, Prop::Artifact, Card::Forest, Card::Island],
            )
            .actions(&[
                ME.activates(BELCHER, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(Card::Forest),
                ME.picks(Prop::Vanilla),
                THEM.life(18),
                ME.has_cards(Zone::Library, 4),
            ]),
    ];
}
