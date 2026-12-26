// Generated from the card store by `just card header`: notes go below the end marker.
//! Radagast, Wizard of Wilds {2}{G}{U}
//! Legendary Creature — Avatar Wizard, 3/5
//!
//! Ward {1}
//! Beasts and Birds you control have ward {1}.
//! Whenever you cast a spell with mana value 5 or greater, choose one —
//! • Create a 3/3 green Beast creature token.
//! • Create a 2/2 blue Bird creature token with flying.
// End of the generated card header.
// Provisional (unread 40d1baf5d481, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Radagast, Wizard of Wilds
static BEAST: CardDef = Token::BeastToken.card();
static BIRD: CardDef = Token::BirdTokenU.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RadagastWizardOfWilds
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Beast),
                    Filter::Subtype(Subtype::Bird),
                ]),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&const { Trigger::casts(Players::You, mana_value_at_least(5)) })
            .choosing(&Modal::choose_one(&[
                Mode::new(&create_tokens(you(), &BEAST, 1), &[]),
                Mode::new(&create_tokens(you(), &BIRD, 1), &[]),
            ])),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card()
    .creating(&[&BEAST, &BIRD]);
