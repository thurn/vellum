// Generated from the card store by `just card header`: notes go below the end marker.
//! The Eleventh Doctor {1}{W}{U}
//! Legendary Creature — Time Lord Doctor, 3/2
//!
//! I. AM. TALKING! — Whenever The Eleventh Doctor deals combat damage to a player, you may exile a
//! card from your hand with a number of time counters on it equal to its mana value. If it doesn't
//! have suspend, it gains suspend.
//! {2}: Target creature with power 3 or less can't be blocked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheEleventhDoctor
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Any),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::Time,
                    count: Amount::ManaValue(those()),
                },
                Effect::Keyword(&KeywordEffect::GainSuspend(those())),
            ])),
        Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(3)]),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "I. AM. TALKING!")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
