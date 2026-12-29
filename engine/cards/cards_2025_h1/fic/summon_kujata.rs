// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Kujata {5}{R}
//! Enchantment Creature — Saga Ox, 7/5
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Lightning — This creature deals 3 damage to each of up to two target creatures.
//! II — Ice — Up to three target creatures can't block this turn.
//! III — Fire — Discard a card, then draw two cards. When you discard a card this way, this
//! creature deals damage equal to that card's mana value to each opponent.
//! Trample, haste
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonKujata
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
        Ability::chapter(2)
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::chapter(3).effect(&sequence(&[
            discard(you(), 1),
            draw(you(), 2),
            reflexive_carrying(
                Condition::Compare(
                    Amount::Count(&Objects::DiscardedBy(&Players::You)),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                3,
                &Amount::ManaValue(Objects::DiscardedBy(&Players::You)),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::DealDamage {
            to: Recipients::Players(Players::EachOpponent),
            amount: Amount::Carried,
        }),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Lightning"),
        FlavorWord::new(1, "Ice"),
        FlavorWord::new(2, "Fire"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
