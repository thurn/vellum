// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Whisperer {R}{R}
//! Creature — Human Shaman, 2/2
//!
//! {R}: This creature gains flying until end of turn.
//! {1}{R}: This creature gets +1/+0 until end of turn.
//! Formidable — {4}{R}{R}: Create a 4/4 red Dragon creature token with flying. Activate only if
//! creatures you control have total power 8 or greater.
// End of the generated card header.
// Provisional (unread 347adad353cf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dragon Whisperer
static DRAGON: CardDef = Token::DragonTokenR44.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DragonWhisperer
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{4}{R}{R}")))
            .only_if(&Condition::Compare(
                Amount::Power(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ))
            .effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .flavor_words(&[FlavorWord::new(2, "Formidable")])
    .card()
    .creating(&[&DRAGON]);
