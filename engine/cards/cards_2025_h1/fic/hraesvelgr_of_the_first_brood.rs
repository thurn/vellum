// Generated from the card store by `just card header`: notes go below the end marker.
//! Hraesvelgr of the First Brood {4}{U}
//! Legendary Creature — Elder Dragon, 5/5
//!
//! Flying, vigilance, ward {2}
//! Shiva's Aid — When Hraesvelgr enters and whenever you cast a noncreature spell, target creature
//! gets +1/+0 until end of turn and can't be blocked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = Trigger::casts(Players::You, noncreature());
const EVENT_TRIGGER_1: Trigger = Trigger::ENTERS.also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::HraesvelgrOfTheFirstBrood
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&EVENT_TRIGGER_1)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::AndShared])])
    .flavor_words(&[FlavorWord::new(1, "Shiva's Aid")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
