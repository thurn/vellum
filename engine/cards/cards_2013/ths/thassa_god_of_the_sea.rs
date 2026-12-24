// Generated from the card store by `just card header`: notes go below the end marker.
//! Thassa, God of the Sea {2}{U}
//! Legendary Enchantment Creature — God, 5/5
//!
//! Indestructible
//! As long as your devotion to blue is less than five, Thassa isn't a creature. (Each {U} in the
//! mana costs of permanents you control counts toward your devotion to blue.)
//! At the beginning of your upkeep, scry 1.
//! {1}{U}: Target creature you control can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 3209ccd99b06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThassaGodOfTheSea
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLUE,
                },
                Comparison::LessThan,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&scry(you(), 1)),
        Ability::activated(Cost::mana(mana("{1}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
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
    .card();
