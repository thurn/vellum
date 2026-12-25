// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Paragon {2}{W}{W}
//! Creature — Angel, 3/4
//!
//! Flying
//! Once during each of your turns, you may play a land from your graveyard or cast a permanent
//! spell with mana value 3 or less from your graveyard. If you do, it gains "When this permanent is
//! put into a graveyard from the battlefield, exile it and you gain 2 life."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraParagon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::play_from_graveyard_each_turn(&GraveyardPlay {
        spells: Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most(3)]),
        changed: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        exile(Objects::TriggeredOnIn(Zone::Graveyard)),
        gain_life(you(), 2),
    ]))])
    .card();
