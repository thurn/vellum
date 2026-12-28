// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo, Luckwearer {1}{U}
//! Legendary Creature — Halfling Rogue, 1/1
//!
//! Bilbo can't be blocked.
//! Whenever Bilbo deals combat damage to a player, draw a card, then discard a card.
//!
//! Burglar's Plot {4}{U}
//! Sorcery — Adventure
//!
//! Exchange control of two target nonland permanents that share a card type. (Then exile this card.
//! You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BilboLuckwearer,
    PrintedShape::BilboLuckwearer,
    &[
        Printed::BilboLuckwearer.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(Objects::This),
                when: When::AsUsual,
            }),
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        ]),
        Printed::BurglarsPlot.abilities(&[Ability::spell()
            .target(
                &TargetSpec::exactly(
                    2,
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .sharing(Quality::CardType),
            )
            .effect(&exchange_control(target(), target()))]),
    ],
);
