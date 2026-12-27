// Generated from the card store by `just card header`: notes go below the end marker.
//! Linessa, Zephyr Mage {3}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! {X}{U}{U}, {T}: Return target creature with mana value X to its owner's hand.
//! Grandeur — Discard another card named Linessa, Zephyr Mage: Target player returns a creature
//! they control to its owner's hand, then repeats this process for an artifact, an enchantment, and
//! a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LinessaZephyrMage
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Named(
            "Linessa, Zephyr Mage",
        ))]))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose(
                target_player(),
                cards_in(
                    Zone::Battlefield,
                    &Players::Target(vellum_card::SpecIx::new(0)),
                    Filter::Types(Types::CREATURE),
                ),
                Prompt::new(Purpose::ReturnToHandCost)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            choose(
                target_player(),
                cards_in(
                    Zone::Battlefield,
                    &Players::Target(vellum_card::SpecIx::new(0)),
                    Filter::Types(Types::ARTIFACT),
                ),
                Prompt::new(Purpose::ReturnToHandCost)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            choose(
                target_player(),
                cards_in(
                    Zone::Battlefield,
                    &Players::Target(vellum_card::SpecIx::new(0)),
                    Filter::Types(Types::ENCHANTMENT),
                ),
                Prompt::new(Purpose::ReturnToHandCost)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            choose(
                target_player(),
                cards_in(
                    Zone::Battlefield,
                    &Players::Target(vellum_card::SpecIx::new(0)),
                    Filter::Types(Types::LAND),
                ),
                Prompt::new(Purpose::ReturnToHandCost)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Grandeur")])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
