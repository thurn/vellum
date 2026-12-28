// Generated from the card store by `just card header`: notes go below the end marker.
//! Titan of Littjara {4}{U}{U}
//! Creature — Illusion, 6/6
//!
//! As this creature enters, choose a creature type.
//! This creature is the chosen type in addition to its other types.
//! Whenever this creature enters or attacks, you may draw a card for each other creature you
//! control that shares a creature type with it. If you do, discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Each other creature you control that shares a creature type with it".
const KIN: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Not(&Filter::OneOf(&Objects::This)),
    Filter::SharesCreatureTypeWithObjects(&Objects::This),
])));

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

static DRAW: Effect = Effect::Draw {
    player: you(),
    count: KIN,
};
static LOOT: Effect = sequence(&[
    may(you(), &DRAW),
    if_then(Condition::Did, &discard(you(), 1)),
]);

pub static CARD: CardDef = Printed::TitanOfLittjara
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: false,
            }],
        }),
        Ability::triggered(&ENTERS_OR_ATTACKS).effect(&LOOT),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
