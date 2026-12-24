// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravos, Soultender {3}{W}{B}
//! Legendary Creature — Human Cleric, 2/2
//!
//! Flying
//! Other creatures you control get +1/+1.
//! At the beginning of your upkeep, you may return target creature card from your graveyard to your
//! hand.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread dfe6ed803e93, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavosSoultender
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
