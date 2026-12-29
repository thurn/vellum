// Generated from the card store by `just card header`: notes go below the end marker.
//! Brigid, Clachan's Heart {2}{W}
//! Legendary Creature — Kithkin Warrior, 3/2
//!
//! Whenever this creature enters or transforms into Brigid, Clachan's Heart, create a 1/1 green and
//! white Kithkin creature token.
//! At the beginning of your first main phase, you may pay {G}. If you do, transform Brigid.
//!
//! Brigid, Doun's Mind
//! Legendary Creature — Kithkin Soldier, 3/2
//!
//! {T}: Add X {G} or X {W}, where X is the number of other creatures you control.
//! At the beginning of your first main phase, you may pay {W}. If you do, transform Brigid.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::mana::{Kinds, Term};

static KITHKIN: CardDef = Token::KithkinToken.card();

const OTHER_CREATURES: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    creature(),
    yours(),
]))));

const GREEN_OR_WHITE: Term = Term {
    kinds: Kinds::Fixed((1 << ManaColor::Green.index()) | (1 << ManaColor::White.index())),
    amount: OTHER_CREATURES,
    uniform: true,
};

pub static CARD: CardDef =
    card_with_shape(
        Card::BrigidClachansHeart,
        PrintedShape::BrigidClachansHeart,
        &[
            Printed::BrigidClachansHeart
                .abilities(&[
                    Ability::triggered(&Trigger::of(
                        TriggerEvent::EntersOrTransformsInto,
                        vellum_card::Subject::This,
                    ))
                    .effect(&create_tokens(you(), &KITHKIN, 1)),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&sequence(&[
                            may_pay(you(), mana("{G}")),
                            if_then(if_you_do(), &transform(this())),
                        ])),
                ])
                .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])]),
            Printed::BrigidDounsMind
                .abilities(&[
                    Ability::mana_of(Cost::of_parts(&[CostPart::TAP]), &[GREEN_OR_WHITE]),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&sequence(&[
                            may_pay(you(), mana("{W}")),
                            if_then(if_you_do(), &transform(this())),
                        ])),
                ])
                .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])]),
        ],
    )
    .creating(&[&KITHKIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
