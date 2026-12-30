// Generated from the card store by `just card header`: notes go below the end marker.
//! Inga and Esika {2}{G}{U}
//! Legendary Creature — Human God, 4/4
//!
//! Creatures you control have vigilance and "{T}: Add one mana of any color. Spend this mana only
//! to cast a creature spell."
//! Whenever you cast a creature spell, if three or more mana from creatures was spent to cast it,
//! draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THREE_FROM_CREATURES: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::ManaSpentFromType {
        objects: Objects::TriggeredOn,
        from: Types::CREATURE,
    }),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::IngaAndEsika
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::grant(0),
            ],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .only_if(&THREE_FROM_CREATURES)
        .effect(&draw(you(), 1)),
    ])
    .grants(&[
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::CREATURE),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
