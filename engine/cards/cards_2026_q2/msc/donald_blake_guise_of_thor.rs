// Generated from the card store by `just card header`: notes go below the end marker.
//! Donald Blake, Guise of Thor {1}{W}
//! Legendary Creature — Human Doctor, 1/3
//!
//! Lifelink
//! Power-up — {4}{W}{W}: Put two +1/+1 counters and a flying counter on Donald Blake. He becomes a
//! God Warrior Hero. (He loses all other creature types. Activate each power-up ability only once.
//! Reduce the cost by his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DonaldBlakeGuiseOfThor
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{W}{W}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            add_counters(this(), CounterKind::Flying, 1),
            modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::God),
                    Modification::AddSubtype(Subtype::Warrior),
                    Modification::AddSubtype(Subtype::Hero),
                ],
                Duration::Indefinite,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
