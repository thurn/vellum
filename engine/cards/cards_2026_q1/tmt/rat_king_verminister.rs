// Generated from the card store by `just card header`: notes go below the end marker.
//! Rat King, Verminister {1}{B}
//! Legendary Creature — Rat Avatar, 1/1
//!
//! Disappear — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, create a 1/1 black Rat creature token and put a +1/+1 counter on Rat King.
//! {T}, Sacrifice three Rats: Return target creature card and all other cards with the same name as
//! that card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

// Token printings as made by: Rat King, Verminister
static RAT: CardDef = Token::RatToken.card();

static SAME_NAME: Filter = Filter::SameNameAs(&target());

pub static CARD: CardDef = Printed::RatKingVerminister
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                create_tokens(you(), &RAT, 1),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_n(Filter::Subtype(Subtype::Rat), 3),
        ]))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))
        .effect(&put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield(Objects::And(
                &target(),
                &cards_in(Zone::Graveyard, &Players::You, SAME_NAME),
            ))
        })),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Disappear")])
    .card()
    .creating(&[&RAT]);
