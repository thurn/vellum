// Generated from the card store by `just card header`: notes go below the end marker.
//! Lazav, Dimir Mastermind {U}{U}{B}{B}
//! Legendary Creature — Shapeshifter, 3/3
//!
//! Hexproof
//! Whenever a creature card is put into an opponent's graveyard from anywhere, you may have Lazav
//! become a copy of that card, except its name is Lazav, Dimir Mastermind, it's legendary in
//! addition to its other types, and it has hexproof and this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever a creature card is put into an opponent's graveyard from anywhere"
static BURIED: Trigger = Trigger::put_into_graveyard_from(
    ZoneSet::ALL,
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
)
.whose(Players::EachOpponent);

/// The ability, which a copy that Lazav becomes has too.
const COPIES_THE_BURIED: Ability = Ability::triggered(&BURIED).effect(&may(
    you(),
    &become_copy_except(
        this(),
        Objects::TriggeredOnIn(Zone::Graveyard),
        ExceptIx::new(0),
    ),
));

pub static CARD: CardDef = Printed::LazavDimirMastermind
    .keywords(Keywords::HEXPROOF)
    .abilities(&[COPIES_THE_BURIED])
    .excepts(&[CopyException(&[
        CopyChange::Name("Lazav, Dimir Mastermind"),
        CopyChange::WithSupertypes(Supertypes::LEGENDARY),
        CopyChange::AddKeywords(Keywords::HEXPROOF),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[COPIES_THE_BURIED])
    .card();
