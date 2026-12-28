// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone-Tongue Basilisk {4}{G}{G}{G}
//! Creature — Basilisk, 4/5
//!
//! Whenever this creature deals combat damage to a creature, destroy that creature at end of
//! combat.
//! Threshold — As long as there are seven or more cards in your graveyard, all creatures able to
//! block this creature do so.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::StoneTongueBasilisk
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(that_card())),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&THRESHOLD),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::new(2, "Threshold")])
    .card();
