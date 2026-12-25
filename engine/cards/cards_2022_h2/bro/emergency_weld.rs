// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergency Weld {1}{B}
//! Sorcery
//!
//! Return target artifact or creature card from your graveyard to your hand. Create a 1/1 colorless
//! Soldier artifact creature token.
// End of the generated card header.
// Provisional (unread 6489461869d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Emergency Weld
static SOLDIER: CardDef = Token::SoldierTokenC.card();

pub static CARD: CardDef = Printed::EmergencyWeld
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            create_tokens(you(), &SOLDIER, 1),
        ]))])
    .card()
    .creating(&[&SOLDIER]);
