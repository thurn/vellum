// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Sentry {2}{W}
//! Creature — Human Soldier, 1/2
//!
//! When this creature dies, create a 3/2 colorless Eldrazi Horror creature token.
//! Delirium — This creature gets +3/+0 as long as there are four or more card types among cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 6a8f9c858581, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Desperate Sentry
static ELDRAZI_HORROR: CardDef = Token::EldraziHorrorToken.card();

pub static CARD: CardDef = Printed::DesperateSentry
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &ELDRAZI_HORROR, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card()
    .creating(&[&ELDRAZI_HORROR]);
