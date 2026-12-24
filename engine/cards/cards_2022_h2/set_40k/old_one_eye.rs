// Generated from the card store by `just card header`: notes go below the end marker.
//! Old One Eye {5}{G}
//! Legendary Creature — Tyranid, 6/6
//!
//! Trample
//! Other creatures you control have trample.
//! When Old One Eye enters, create a 5/5 green Tyranid creature token.
//! Fast Healing — At the beginning of your first main phase, you may discard two cards. If you do,
//! return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d68e28d40803, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Old One Eye
static TYRANID: CardDef = Token::TyranidTokenG55.card();

pub static CARD: CardDef = Printed::OldOneEye
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        when_enters(&create_tokens(you(), &TYRANID, 1)),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .in_graveyard()
            .effect(&sequence(&[
                may(you(), &discard(you(), 2)),
                if_then(Condition::Did, &return_to_hand(this())),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(2, "Fast Healing")])
    .card()
    .creating(&[&TYRANID]);
