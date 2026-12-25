// Generated from the card store by `just card header`: notes go below the end marker.
//! Surge Engine {2}
//! Artifact Creature — Construct, 3/2
//!
//! Defender
//! {U}: This creature loses defender and gains "This creature can't be blocked."
//! {2}{U}: This creature becomes blue and has base power and toughness 5/4. Activate only if this
//! creature doesn't have defender.
//! {4}{U}{U}: Draw three cards. Activate only if this creature is blue and only once.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LOST_DEFENDER: Condition = Condition::Is(
    Objects::This,
    Filter::Not(&Filter::Keywords(Keywords::DEFENDER)),
);
const IS_BLUE: Condition = Condition::Is(Objects::This, Filter::Colors(Colors::BLUE));

pub static CARD: CardDef = Printed::SurgeEngine
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[
                Modification::LoseKeywords(Keywords::DEFENDER),
                Modification::grant(0),
            ],
            Duration::Indefinite,
        )),
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .only_if(&LOST_DEFENDER)
            .effect(&modify(
                this(),
                &[
                    Modification::SetColors(Colors::BLUE),
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(4)),
                ],
                Duration::Indefinite,
            )),
        Ability::activated(Cost::mana(mana("{4}{U}{U}")))
            .only_if(&IS_BLUE)
            .activate_only_once()
            .effect(&draw(you(), 3)),
    ])
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
