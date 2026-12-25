// Generated from the card store by `just card header`: notes go below the end marker.
//! Eumidian Hatchery
//! Land
//!
//! {T}, Pay 1 life: Add {B}. Put a hatchling counter on this land.
//! When this land is put into a graveyard from the battlefield, for each hatchling counter on it,
//! create a 1/1 black Insect creature token with flying.
// End of the generated card header.
// Provisional (unread 5aed65217032, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Eumidian Hatchery
static INSECT: CardDef = Token::InsectToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EumidianHatchery
    .abilities(&[
        Ability::mana_then(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Black)),
                add_counters(this(), CounterKind::Hatchling, 1),
            ]),
        ),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &INSECT,
            Amount::Counters(Objects::This, CounterKind::Hatchling),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&INSECT]);
