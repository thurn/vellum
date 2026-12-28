// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaya Ballard, Task Mage {1}{R}{R}
//! Legendary Creature — Human Spellshaper, 2/2
//!
//! {R}, {T}, Discard a card: Destroy target blue permanent.
//! {1}{R}, {T}, Discard a card: Jaya Ballard deals 3 damage to any target. A creature dealt damage
//! this way can't be regenerated this turn.
//! {5}{R}{R}, {T}, Discard a card: Jaya Ballard deals 6 damage to each creature and each player.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JayaBallardTaskMage
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{R}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Colors(Colors::BLUE),
        ))
        .effect(&destroy(target())),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            if_then(
                exists(&Objects::Matching(&target(), creature())),
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Regenerate(those()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ),
        ])),
        Ability::activated(Cost::of(
            mana("{5}{R}{R}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(6),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
