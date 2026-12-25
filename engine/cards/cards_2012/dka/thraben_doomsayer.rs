// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Doomsayer {1}{W}{W}
//! Creature — Human Cleric, 2/2
//!
//! {T}: Create a 1/1 white Human creature token.
//! Fateful hour — As long as you have 5 or less life, other creatures you control get +2/+2.
// End of the generated card header.
// Provisional (unread ad89271908ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thraben Doomsayer
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef = Printed::ThrabenDoomsayer
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&create_tokens(you(), &HUMAN, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: Some(Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtMost,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Fateful hour")])
    .card()
    .creating(&[&HUMAN]);
