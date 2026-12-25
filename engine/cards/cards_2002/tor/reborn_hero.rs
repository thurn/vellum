// Generated from the card store by `just card header`: notes go below the end marker.
//! Reborn Hero {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! Vigilance
//! Threshold — As long as there are seven or more cards in your graveyard, this creature has "When
//! this creature dies, you may pay {W}{W}. If you do, return this card to the battlefield under
//! your control."
// End of the generated card header.
// Provisional (unread 9719b8cdf11c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::RebornHero
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        may_pay(you(), mana("{W}{W}")),
        if_then(
            if_you_do(),
            &put_onto_battlefield(&PutOnto {
                objects: Objects::TriggeredOnIn(Zone::Graveyard),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ]))])
    .card();
