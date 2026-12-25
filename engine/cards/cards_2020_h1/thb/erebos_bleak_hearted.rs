// Generated from the card store by `just card header`: notes go below the end marker.
//! Erebos, Bleak-Hearted {3}{B}
//! Legendary Enchantment Creature — God, 5/6
//!
//! Indestructible
//! As long as your devotion to black is less than five, Erebos isn't a creature.
//! Whenever another creature you control dies, you may pay 2 life. If you do, draw a card.
//! {1}{B}, Sacrifice another creature: Target creature gets -2/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 0859ac000588, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ErebosBleakHearted
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLACK,
                },
                Comparison::LessThan,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)])),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
