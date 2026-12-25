// Generated from the card store by `just card header`: notes go below the end marker.
//! Discerning Financier {2}{W}
//! Creature — Human Noble, 2/3
//!
//! At the beginning of your upkeep, if an opponent controls more lands than you, create a Treasure
//! token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
//! {2}{W}: Choose another player. That player gains control of target Treasure you control. You
//! draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::DiscerningFinancier
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Most(Players::EachOpponent, &LANDS),
                Comparison::MoreThan,
                Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
            ))
            .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::mana(mana("{2}{W}")))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Treasure),
                yours(),
            ])))
            .effect(&sequence(&[
                choose_value(you(), ChosenKind::Opponent),
                modify(
                    target(),
                    &[Modification::ControlBy(&Players::Chosen)],
                    Duration::Indefinite,
                ),
                draw(you(), 1),
            ])),
    ])
    .card()
    .creating(&[&TREASURE]);
