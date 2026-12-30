// Generated from the card store by `just card header`: notes go below the end marker.
//! Ob Nixilis of the Black Oath {3}{B}{B}
//! Legendary Planeswalker — Nixilis, loyalty 3
//!
//! +2: Each opponent loses 1 life. You gain life equal to the life lost this way.
//! −2: Create a 5/5 black Demon creature token with flying. You lose 2 life.
//! −8: You get an emblem with "{1}{B}, Sacrifice a creature: You gain X life and draw X cards,
//! where X is the sacrificed creature's power."
//! Ob Nixilis of the Black Oath can be your commander.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ob Nixilis of the Black Oath
static DEMON: CardDef = Token::DemonTokenB55.keywords(Keywords::FLYING).card();

pub static EMBLEM: CardDef = card(
    "Ob Nixilis of the Black Oath Emblem",
    &[Face::EMPTY.abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice(creature())],
    ))
    .effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        },
        Effect::Draw {
            player: you(),
            count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        },
    ]))])],
);

pub static CARD: CardDef = Printed::ObNixilisOfTheBlackOath
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            create_tokens(you(), &DEMON, 1),
            lose_life(you(), 2),
        ])),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Stop]),
        Wording::of(1).says_you_at(&[1]).joined(&[Join::Stop]),
    ])
    .card()
    .creating(&[&DEMON, &EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The life gained is the total both opponents lost")
            .seats(3)
            .battlefield(P0, &[Card::ObNixilisOfTheBlackOath])
            .actions(&[
                ME.activates(Card::ObNixilisOfTheBlackOath, 0),
                Resolve,
                ME.life(22),
                THEM.life(19),
                Player(P2).life(19),
            ]),
        Scenario::new("The emblem counts the sacrificed creature's power")
            .permanents(
                P0,
                &[Permanent::new(Card::ObNixilisOfTheBlackOath).counters(CounterKind::Loyalty, 8)],
            )
            .battlefield(P0, &[Prop::Flier, Card::Swamp, Card::Swamp])
            .library(P0, &[Card::Plains; 4])
            .actions(&[
                ME.activates(Card::ObNixilisOfTheBlackOath, 2),
                Resolve,
                ME.activates("Ob Nixilis of the Black Oath Emblem", 0),
                Resolve,
                ME.life(23),
                ME.has_cards(Zone::Hand, 3),
            ]),
    ];
}
