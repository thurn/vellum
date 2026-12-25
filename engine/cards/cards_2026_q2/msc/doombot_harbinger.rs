// Generated from the card store by `just card header`: notes go below the end marker.
//! Doombot Harbinger {2}{B}
//! Artifact Creature — Robot Villain, 2/1
//!
//! Flying
//! When this creature enters, you may mill four cards. (You may put the top four cards of your
//! library into your graveyard.)
//! When this creature dies, you may exile this card. When you do, return target creature card from
//! your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 96d905c9e18f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoombotHarbinger
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&may(you(), &mill(you(), 4))),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may(you(), &exile(that_card_from_your_graveyard())),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
