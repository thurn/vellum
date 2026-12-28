// Generated from the card store by `just card header`: notes go below the end marker.
//! Galactus, Devourer of Worlds {10}
//! Legendary Creature — Elder Alien, 12/12
//!
//! Flying, trample, indestructible
//! When Galactus enters, exile target permanent.
//! Insatiable Hunger — Galactus attacks an opponent with the most life among your opponents each
//! combat if able unless you control a creature named Silver Surfer, Galactus's Herald.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSATIABLE_HUNGER: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackHighestLifeOpponent,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::GalactusDevourerOfWorlds
    .keywords(
        Keywords::FLYING
            .union(Keywords::TRAMPLE)
            .union(Keywords::INDESTRUCTIBLE),
    )
    .abilities(&[
        when_enters(&exile(target())).target(&TargetSpec::permanent(Filter::Any)),
        Ability::rule_change(&INSATIABLE_HUNGER).only_if(&Condition::Not(&exists(&permanents(
            Filter::All(&[
                creature_you_control(),
                Filter::Named("Silver Surfer, Galactus's Herald"),
            ]),
        )))),
    ])
    .flavor_words(&[FlavorWord::new(1, "Insatiable Hunger")])
    .card();
