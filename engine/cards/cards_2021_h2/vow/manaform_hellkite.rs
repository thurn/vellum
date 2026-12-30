// Generated from the card store by `just card header`: notes go below the end marker.
//! Manaform Hellkite {2}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever you cast a noncreature spell, create an X/X red Dragon Illusion creature token with
//! flying and haste, where X is the amount of mana spent to cast that spell. Exile that token at
//! the beginning of the next end step.
// End of the generated card header.
// Provisional (unread de6264a82119, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Manaform Hellkite
use vellum_card::SizedTokens;
static DRAGON_ILLUSION: CardDef = Token::DragonIllusionToken
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_DRAGON_ILLUSION: SizedTokens = SizedTokens {
    player: you(),
    token: &DRAGON_ILLUSION,
    count: Amount::Fixed(1),
    size: Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
};

pub static CARD: CardDef = Printed::ManaformHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .where_x()
            .effect(&sequence(&[
                Effect::CreateSizedTokens(&SIZED_DRAGON_ILLUSION),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Spell)),
        (1, Reference::That(ReferenceNoun::Token)),
    ])])
    .card()
    .creating(&[&DRAGON_ILLUSION]);
