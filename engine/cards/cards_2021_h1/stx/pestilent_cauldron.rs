// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilent Cauldron {2}{B}
//! Artifact
//!
//! {T}, Discard a card: Create a 1/1 black and green Pest creature token with "When this token
//! dies, you gain 1 life."
//! {1}, {T}: Each opponent mills cards equal to the amount of life you gained this turn.
//! {4}, {T}: Exile four target cards from a single graveyard. Draw a card.
//!
//! Restorative Burst {3}{G}{G}
//! Sorcery
//!
//! Return up to two target creature, land, and/or planeswalker cards from your graveyard to your
//! hand. Each player gains 4 life. Exile Restorative Burst.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::PestilentCauldron,
    PrintedShape::PestilentCauldron,
    &[
        Printed::PestilentCauldron.abilities(&[
            Ability::activated(Cost::of_parts(&[
                CostPart::TAP,
                CostPart::discard(Filter::Any),
            ]))
            .effect(&create_tokens(you(), &PEST, 1)),
            Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&Effect::Mill {
                player: each_opponent(),
                count: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            }),
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
                .target(
                    &TargetSpec::exactly(4, TargetKind::GraveyardCard, Filter::Any).same_owner(),
                )
                .effect(&sequence(&[exile(target()), draw(you(), 1)])),
        ]),
        Printed::RestorativeBurst.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(
                        Types::CREATURE
                            .union(Types::LAND)
                            .union(Types::PLANESWALKER),
                    ),
                    yours(),
                ]),
            ))
            .effect(&sequence(&[
                return_to_hand(target()),
                gain_life(Players::EachPlayer, 4),
                exile(this()),
            ]))]),
    ],
)
.creating(&[&PEST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAULDRON: &str = Card::PestilentCauldron;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Pestilent Cauldron exiles four cards of one graveyard")
                .battlefield(
                    P0,
                    &[CAULDRON, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
                )
                .graveyard(P0, &[Card::Island; 3])
                .graveyard(P1, &[Card::Forest; 4])
                .actions(&[
                    ME.activates(CAULDRON, 2),
                    Resolve,
                    THEM.has(Zone::Exile, Card::Forest, 4),
                    ME.has(Zone::Graveyard, Card::Island, 3),
                    ME.has_cards(Zone::Hand, 1),
                ]),
        ];
}
