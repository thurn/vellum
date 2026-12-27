// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Rebirth {4}{W}{W}
//! Sorcery
//!
//! Destroy all creatures, then create an X/X colorless Phyrexian Horror artifact creature token,
//! where X is the number of creatures destroyed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Phyrexian Rebirth
use vellum_card::SizedTokens;
static PHYREXIAN_HORROR: CardDef = Token::PhyrexianHorrorToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_PHYREXIAN_HORROR: SizedTokens = SizedTokens {
    player: you(),
    token: &PHYREXIAN_HORROR,
    count: Amount::Fixed(1),
    size: Amount::DestroyedThisWay,
};

pub static CARD: CardDef = Printed::PhyrexianRebirth
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::CREATURE))),
        Effect::CreateSizedTokens(&SIZED_PHYREXIAN_HORROR),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&PHYREXIAN_HORROR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// The cast of Gemrazer for its mutate cost, its first option.
    const MUTATE: Action = Action::Cast {
        player: P0,
        card: Card::Gemrazer,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // A mutated creature is one creature made of two cards, so X is 1.
        Scenario::new("a destroyed mutated creature counts once for X")
            .interaction(&[Card::Gemrazer])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::GrizzlyBears,
                ],
            )
            .hand(P0, &[Card::Gemrazer, Card::PhyrexianRebirth])
            .actions(&[
                MUTATE,
                Resolve,
                ME.no(),
                ME.casts(Card::PhyrexianRebirth),
                Resolve,
                ME.has(Zone::Graveyard, Card::Gemrazer, 1),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                ME.token_pt("Phyrexian Horror Token", 1, 1),
            ]),
    ];
}
