// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America, Super-Soldier {1}{W}{W}
//! Legendary Creature — Human Soldier Hero, 3/2
//!
//! First strike
//! Captain America enters with a shield counter on him. (If he would be dealt damage or destroyed,
//! remove a shield counter from him instead.)
//! As long as Captain America has a shield counter on him, you and other Heroes you control have
//! hexproof.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHIELDED: Condition = Condition::Is(
    Objects::This,
    Filter::WithCounter(Some(CounterKind::Shield)),
);

pub static CARD: CardDef = Printed::CaptainAmericaSuperSoldier
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shield,
            &Amount::Fixed(1),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        })
        .only_if(&SHIELDED),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Hero),
                Filter::Whose(&Players::You),
            ]))),
            condition: Some(SHIELDED),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        })
        .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
