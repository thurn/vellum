// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromancer's Familiar {3}{B}
//! Creature — Bird Spirit, 3/1
//!
//! Flying
//! Hellbent — This creature has lifelink as long as you have no cards in hand.
//! {B}, Discard a card: This creature gains indestructible until end of turn. Tap it.
// End of the generated card header.
// Provisional (unread 811aa02e6b89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecromancersFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            )),
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::discard(Filter::Any)])).effect(
            &sequence(&[
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                Effect::Tap(this()),
            ]),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Hellbent")])
    .card();
