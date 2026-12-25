// Generated from the card store by `just card header`: notes go below the end marker.
//! Jedit Ojanen, Mercenary {1}{W}{U}
//! Legendary Creature — Cat Mercenary, 3/3
//!
//! Whenever Jedit Ojanen or another legendary creature you control enters, you may pay {G}. If you
//! do, create a 2/2 green Cat Warrior creature token with forestwalk. (It can't be blocked as long
//! as defending player controls a Forest.)
// End of the generated card header.
// Provisional (unread e0ecb832aa02, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jedit Ojanen, Mercenary
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);
static CAT_WARRIOR: CardDef = Token::CatWarriorToken.keywords(Keywords::FORESTWALK).card();

pub static CARD: CardDef = Printed::JeditOjanenMercenary
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{G}")),
        if_then(if_you_do(), &create_tokens(you(), &CAT_WARRIOR, 1)),
    ]))])
    .card()
    .creating(&[&CAT_WARRIOR]);
