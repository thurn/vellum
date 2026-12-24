// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Guildmage {B/R}{B/R}
//! Creature — Zombie Shaman, 2/2
//!
//! ({B/R} can be paid with either {B} or {R}.)
//! {3}{B}, Discard a card: Target creature gets -2/-2 until end of turn.
//! {3}{R}: Create a 2/1 red Goblin creature token with haste. Exile it at the beginning of the next
//! end step.
// End of the generated card header.
// Provisional (unread cfd2c58bef17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rakdos Guildmage
static GOBLIN: CardDef = Token::GoblinTokenR21.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::RakdosGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::discard(Filter::Any)]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{3}{R}"))).effect(&sequence(&[
            create_tokens(you(), &GOBLIN, 1),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card()
    .creating(&[&GOBLIN]);
