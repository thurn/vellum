// Generated from the card store by `just card header`: notes go below the end marker.
//! Prossh, Skyraider of Kher {3}{B}{R}{G}
//! Legendary Creature — Dragon, 5/5
//!
//! When you cast this spell, create X 0/1 red Kobold creature tokens named Kobolds of Kher Keep,
//! where X is the amount of mana spent to cast it.
//! Flying
//! Sacrifice another creature: Prossh gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Prossh, Skyraider of Kher
static KOBOLDS_OF_KHER_KEEP: CardDef = Token::KoboldsOfKherKeep.card();

pub static CARD: CardDef = Printed::ProsshSkyraiderOfKher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &KOBOLDS_OF_KHER_KEEP,
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Arrival::NONE,
            )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&KOBOLDS_OF_KHER_KEEP]);
