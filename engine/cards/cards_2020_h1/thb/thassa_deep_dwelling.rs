// Generated from the card store by `just card header`: notes go below the end marker.
//! Thassa, Deep-Dwelling {3}{U}
//! Legendary Enchantment Creature — God, 6/5
//!
//! Indestructible
//! As long as your devotion to blue is less than five, Thassa isn't a creature.
//! At the beginning of your end step, exile up to one other target creature you control, then
//! return that card to the battlefield under your control.
//! {3}{U}: Tap another target creature.
// End of the generated card header.
// Provisional (unread 67f58c664965, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThassaDeepDwelling
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLUE,
                },
                Comparison::LessThan,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ])),
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&Effect::Tap(target())),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
