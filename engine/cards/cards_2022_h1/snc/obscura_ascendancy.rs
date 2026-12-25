// Generated from the card store by `just card header`: notes go below the end marker.
//! Obscura Ascendancy {W}{U}{B}
//! Enchantment
//!
//! Whenever you cast a spell, if its mana value is equal to 1 plus the number of soul counters on
//! this enchantment, put a soul counter on this enchantment, then create a 2/2 white Spirit
//! creature token with flying.
//! As long as there are five or more soul counters on this enchantment, Spirits you control get
//! +3/+3.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Obscura Ascendancy
static SPIRIT: CardDef = Token::SpiritTokenW22.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ObscuraAscendancy
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::ManaValue(Objects::TriggeredOn),
                Comparison::Equal,
                Amount::Plus(1, &Amount::Counters(Objects::This, CounterKind::Soul)),
            ))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::Soul, 1),
                create_tokens(you(), &SPIRIT, 1),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Spirit),
            ])),
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Soul),
                Comparison::AtLeast,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&SPIRIT]);
