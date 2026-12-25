// Generated from the card store by `just card header`: notes go below the end marker.
//! Rith, Liberated Primeval {2}{R}{G}{W}
//! Legendary Creature — Dragon, 5/5
//!
//! Flying, ward {2}
//! Other Dragons you control have ward {2}.
//! At the beginning of your end step, if a creature or planeswalker an opponent controlled was
//! dealt excess damage this turn, create a 4/4 red Dragon creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Rith, Liberated Primeval
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RithLiberatedPrimeval
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dragon),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::DealtExcessDamage(Players::EachOpponent))
            .effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card()
    .creating(&[&DRAGON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
