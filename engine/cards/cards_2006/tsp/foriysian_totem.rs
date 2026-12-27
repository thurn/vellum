// Generated from the card store by `just card header`: notes go below the end marker.
//! Foriysian Totem {3}
//! Artifact
//!
//! {T}: Add {R}.
//! {4}{R}: This artifact becomes a 4/4 red Giant artifact creature with trample until end of turn.
//! As long as this artifact is a creature, it can block an additional creature each combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForiysianTotem
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::mana(mana("{4}{R}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::RED),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Giant),
            ],
            Duration::EndOfTurn,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::This, 1),
            when: When::AsUsual,
        })
        .only_if(&Condition::Is(this(), Filter::Types(Types::CREATURE))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
