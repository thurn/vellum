// Generated from the card store by `just card header`: notes go below the end marker.
//! Genesis {4}{G}
//! Creature — Incarnation, 4/4
//!
//! At the beginning of your upkeep, if this creature is in your graveyard, you may pay {2}{G}. If
//! you do, return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const IN_GRAVEYARD: Condition = Condition::Is(Objects::This, Filter::InZone(Zone::Graveyard));

pub static CARD: CardDef = Printed::Genesis
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&IN_GRAVEYARD)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{2}{G}")),
                if_then(if_you_do(), &return_to_hand(target())),
            ])),
    ])
    .card();
