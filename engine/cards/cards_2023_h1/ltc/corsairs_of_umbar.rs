// Generated from the card store by `just card header`: notes go below the end marker.
//! Corsairs of Umbar {3}{U}
//! Creature — Human Pirate, 3/3
//!
//! {2}{U}: Target Goblin, Orc, or Pirate can't be blocked this turn.
//! Whenever this creature deals combat damage to a player, amass Orcs 3. (Put three +1/+1 counters
//! on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc
//! Army creature token first.)
// End of the generated card header.
// Provisional (unread a9c2714bcbe0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorsairsOfUmbar
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Subtype(Subtype::Orc),
                    Filter::Subtype(Subtype::Pirate),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&amass(crate::tokens::ORCS, 3)),
    ])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
