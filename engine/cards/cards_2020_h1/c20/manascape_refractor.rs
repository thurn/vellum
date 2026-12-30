// Generated from the card store by `just card header`: notes go below the end marker.
//! Manascape Refractor {3}
//! Artifact
//!
//! This artifact enters tapped.
//! This artifact has all activated abilities of all lands on the battlefield.
//! You may spend mana as though it were mana of any color to pay the activation costs of this
//! artifact's abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LENT: Lent = Lent {
    from: LentFrom::Battlefield(Filter::Types(Types::LAND)),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::ManascapeRefractor
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAsAnyColor(Filter::OneOf(&Objects::This)),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REFRACTOR: &str = Card::ManascapeRefractor;
    const WOLF_RUN: &str = Card::KessigWolfRun;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("red mana pays the green of an ability it has from an opponent's land")
                .interaction(&[Card::KessigWolfRun])
                .battlefield(
                    P0,
                    &[REFRACTOR, Card::Mountain, Card::Mountain, Prop::Vanilla],
                )
                .battlefield(P1, &[WOLF_RUN])
                .actions(&[
                    ME.activates_lent(REFRACTOR, 0, 3),
                    Resolve,
                    ME.tapped(Card::Mountain, 2),
                ]),
        ];
}
