// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilt-Leaf Ambush {2}{G}
//! Kindred Instant — Elf
//!
//! Create two 1/1 green Elf Warrior creature tokens. Clash with an opponent. If you win, those
//! creatures gain deathtouch until end of turn. (Each clashing player reveals the top card of their
//! library, then puts that card on their choice of the top or bottom. A player wins if their card
//! had a greater mana value. Any amount of damage a creature with deathtouch deals to a creature is
//! enough to destroy it.)
// End of the generated card header.
// Provisional (unread a894aed056f9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gilt-Leaf Ambush
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::GiltLeafAmbush
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &ELF_WARRIOR, 2),
        clash_with_an_opponent(),
        if_then(
            if_you_win_the_clash(),
            &modify(
                those(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&ELF_WARRIOR]);
