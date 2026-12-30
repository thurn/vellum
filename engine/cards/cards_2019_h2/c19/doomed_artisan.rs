// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomed Artisan {2}{W}
//! Creature — Human Artificer, 1/1
//!
//! Sculptures you control can't attack or block.
//! At the beginning of your end step, create a colorless Sculpture artifact creature token with
//! "This token's power and toughness are each equal to the number of Sculptures you control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Doomed Artisan
static SCULPTURE: CardDef = Token::SculptureToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Sculpture),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Sculpture),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();

const SCULPTURES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Sculpture),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::DoomedArtisan
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(SCULPTURES),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(SCULPTURES),
            when: When::Never,
        })
        .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
            you(),
            &SCULPTURE,
            1,
        )),
    ])
    .card()
    .creating(&[&SCULPTURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
