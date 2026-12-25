// Generated from the card store by `just card header`: notes go below the end marker.
//! Insidious Roots {B}{G}
//! Enchantment
//!
//! Creature tokens you control have "{T}: Add one mana of any color."
//! Whenever one or more creature cards leave your graveyard, create a 0/1 green Plant creature
//! token, then put a +1/+1 counter on each Plant you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PLANT: CardDef = Token::PlantToken.card();

pub static CARD: CardDef = Printed::InsidiousRoots
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), Filter::Token, yours()])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::leaves_graveyard(Players::You, creature()).batched()).effect(
            &sequence(&[
                create_tokens(you(), &PLANT, 1),
                add_counters(
                    permanents(Filter::All(&[Filter::Subtype(Subtype::Plant), yours()])),
                    CounterKind::PlusOne,
                    1,
                ),
            ]),
        ),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .grants(&[Ability::mana(Cost::TAP, ManaSet::any_color(1))])
    .card()
    .creating(&[&PLANT]);
