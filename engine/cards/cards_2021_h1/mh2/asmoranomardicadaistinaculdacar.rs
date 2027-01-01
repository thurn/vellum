// Generated from the card store by `just card header`: notes go below the end marker.
//! Asmoranomardicadaistinaculdacar
//! Legendary Creature — Human Wizard, 3/3
//!
//! As long as you've discarded a card this turn, you may pay {B/R} to cast this spell.
//! When Asmoranomardicadaistinaculdacar enters, you may search your library for a card named The
//! Underworld Cookbook, reveal it, put it into your hand, then shuffle.
//! Sacrifice two Foods: Target creature deals 6 damage to itself.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "As long as you've discarded a card this turn".
static DISCARDED: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::Asmoranomardicadaistinaculdacar
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Named("The Underworld Cookbook"),
                Found::RevealToHand,
            ),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Food),
            2,
        )]))
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: target(),
            parts: &[(Recipients::Permanents(target()), Amount::Fixed(6))],
        })),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Alternative {
        condition: Some(&DISCARDED),
        cost: mana("{B/R}"),
        parts: &[],
    }])
    .card();
