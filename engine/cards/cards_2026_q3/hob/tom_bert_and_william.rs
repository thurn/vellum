// Generated from the card store by `just card header`: notes go below the end marker.
//! Tom, Bert, and William {3}{B}{G}
//! Legendary Creature — Troll, 5/5
//!
//! {1}, Sacrifice another creature: Draw cards equal to the sacrificed creature's power, then
//! discard a card.
//! When Tom, Bert, and William die, if they were a creature, return them to the battlefield.
//! They're an artifact. (They're no longer a creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RETURNED: PutOnto = PutOnto {
    changed: &[Modification::SetTypes(Types::ARTIFACT)],
    ..onto_battlefield_under(Objects::TriggeredOnIn(Zone::Graveyard), Players::You)
};

pub static CARD: CardDef = Printed::TomBertAndWilliam
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            },
            discard(you(), 1),
        ])),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Is(Objects::TriggeredOn, creature()))
            .effect(&put_onto_battlefield(&RETURNED)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
