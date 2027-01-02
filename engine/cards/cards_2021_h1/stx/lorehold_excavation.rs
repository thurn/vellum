// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorehold Excavation {R}{W}
//! Enchantment
//!
//! At the beginning of your end step, mill a card. If a land card was milled this way, you gain 1
//! life. Otherwise, this enchantment deals 1 damage to each opponent. (To mill a card, put the top
//! card of your library into your graveyard.)
//! {5}, Exile a creature card from your graveyard: Create a tapped 3/2 red and white Spirit
//! creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lorehold Excavation
static SPIRIT: CardDef = Token::SpiritTokenWr.card();

pub static CARD: CardDef = Printed::LoreholdExcavation
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            mill(you(), 1),
            if_else(
                Condition::Compare(
                    Amount::Count(&Objects::Matching(
                        &Objects::Those,
                        Filter::Types(Types::LAND),
                    )),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &gain_life(you(), 1),
                &Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Fixed(1),
                },
            ),
        ])),
        Ability::activated(Cost::of(
            mana("{5}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&create_tapped_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EXCAVATION: &str = Card::LoreholdExcavation;

    // The Water Crystal makes an opponent mill five cards instead of one. One land among them
    // is enough to gain life instead of dealing damage.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Lorehold Excavation gains life when one of several milled cards is a land",
    )
    .interaction(&[Card::TheWaterCrystal, Card::LightningBolt])
    .battlefield(P0, &[EXCAVATION])
    .battlefield(P1, &[Card::TheWaterCrystal])
    .library(
        P0,
        &[
            Card::LightningBolt,
            Card::LightningBolt,
            Card::Mountain,
            Card::LightningBolt,
            Card::LightningBolt,
        ],
    )
    .actions(&[
        advance_to(1, TurnStep::End),
        Resolve,
        ME.has(Zone::Graveyard, Card::Mountain, 1),
        ME.life(21),
        THEM.life(20),
    ])];
}
