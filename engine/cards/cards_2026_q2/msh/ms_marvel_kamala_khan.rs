// Generated from the card store by `just card header`: notes go below the end marker.
//! Ms. Marvel, Kamala Khan {2}{U}
//! Legendary Creature — Mutant Inhuman Hero, 1/4
//!
//! Reach, vigilance
//! You have no maximum hand size.
//! Embiggen Fist — Whenever you cast a spell that targets a creature you control, draw a card.
//! Until end of turn, Ms. Marvel gains "Ms. Marvel's base power is equal to the number of cards in
//! your hand."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MsMarvelKamalaKhan
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(permanents(creature_you_control())),
                only: false,
            },
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            modify(this(), &[Modification::grant(0)], Duration::EndOfTurn),
        ])),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::SetBasePower(&Amount::Count(&cards_in(
            Zone::Hand,
            &Players::You,
            Filter::Any,
        )))],
    })])
    .flavor_words(&[FlavorWord::new(1, "Embiggen Fist")])
    .card();
