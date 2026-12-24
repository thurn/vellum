// Generated from the card store by `just card header`: notes go below the end marker.
//! Oko, the Ringleader {2}{G}{U}
//! Legendary Planeswalker — Oko, loyalty 3
//!
//! At the beginning of combat on your turn, Oko becomes a copy of up to one target creature you
//! control until end of turn, except he has hexproof.
//! +1: Draw two cards. If you've committed a crime this turn, discard a card. Otherwise, discard
//! two cards.
//! −1: Create a 3/3 green Elk creature token.
//! −5: For each other nonland permanent you control, create a token that's a copy of that
//! permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oko, the Ringleader
static ELK: CardDef = Token::ElkToken.card();

pub static CARD: CardDef = Printed::OkoTheRingleader
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            draw(you(), 2),
            if_else(
                Condition::Compare(
                    Amount::Tally(Players::You, Tally::Crimes, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &discard(you(), 1),
                &discard(you(), 2),
            ),
        ])),
        Ability::activated(Cost::loyalty(-1)).effect(&create_tokens(you(), &ELK, 1)),
        // One instruction, so the tokens all enter as one event (CR 608.2f).
        Ability::activated(Cost::loyalty(-5)).effect(&create_copy(
            you(),
            Objects::Other(&permanents(Filter::All(&[nonland(), yours()]))),
        )),
    ])
    .excepts(&[CopyException(&[CopyChange::AddKeywords(
        Keywords::HEXPROOF,
    )])])
    .card()
    .creating(&[&ELK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Every copy is made at once, so the copy of the token doubler doubles none of them.
        Scenario::new("the last ability copies a token doubler and a creature at once")
            .interaction(&[Card::AnointedProcession])
            .permanents(
                P0,
                &[Permanent::new(Card::OkoTheRingleader).counters(CounterKind::Loyalty, 5)],
            )
            .battlefield(P0, &[Card::AnointedProcession, Card::GrizzlyBears])
            .actions(&[
                ME.activates(Card::OkoTheRingleader, 3),
                Resolve,
                ME.controls(Card::AnointedProcession, 3),
                ME.controls(Card::GrizzlyBears, 3),
            ]),
    ];
}
