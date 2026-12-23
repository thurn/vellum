// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidequest: Raise a Chocobo {1}{G}
//! Enchantment
//!
//! When this enchantment enters, create a 2/2 green Bird creature token with "Whenever a land you
//! control enters, this token gets +1/+0 until end of turn."
//! At the beginning of your first main phase, if you control four or more Birds, transform this
//! enchantment.
//!
//! Black Chocobo
//! Creature — Bird, 2/2
//!
//! When this permanent transforms into Black Chocobo, search your library for a land card, put it
//! onto the battlefield tapped, then shuffle.
//! Landfall — Whenever a land you control enters, Birds you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const BIRDS_YOU_CONTROL: Filter = Filter::All(&[Filter::Subtype(Subtype::Bird), yours()]);

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[land(), yours()])),
);

static BIRD: CardDef = Token::BirdTokenG
    .abilities(
        &[Ability::triggered(&LAND_YOU_CONTROL_ENTERS).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::SidequestRaiseAChocobo,
    PrintedShape::SidequestRaiseAChocobo,
    &[
        Printed::SidequestRaiseAChocobo.abilities(&[
            when_enters(&create_tokens(you(), &BIRD, 1)),
            Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Count(&permanents(BIRDS_YOU_CONTROL)),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ))
                .effect(&transform(this())),
        ]),
        Printed::BlackChocobo.abilities(&[
            Ability::triggered(&Trigger::of(TriggerEvent::Transforms, Subject::This))
                .effect(&search(you(), land(), Found::OntoBattlefieldTapped)),
            Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
                .landfall()
                .effect(&modify(
                    permanents(BIRDS_YOU_CONTROL),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                )),
        ]),
    ],
)
.creating(&[&BIRD]);
