// Generated from the card store by `just card header`: notes go below the end marker.
//! Ishkanah, Grafwidow {4}{G}
//! Legendary Creature — Spider, 3/5
//!
//! Reach
//! Delirium — When Ishkanah enters, if there are four or more card types among cards in your
//! graveyard, create three 1/2 green Spider creature tokens with reach.
//! {6}{B}: Target opponent loses 1 life for each Spider you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ishkanah, Grafwidow
static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::IshkanahGrafwidow
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&create_tokens(you(), &SPIDER, 3)),
        Ability::activated(Cost::mana(mana("{6}{B}")))
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Spider),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card()
    .creating(&[&SPIDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
