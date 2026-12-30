// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander Liara Portyr {3}{R}{W}
//! Legendary Creature — Human Soldier, 5/3
//!
//! Whenever you attack, spells you cast from exile this turn cost {X} less to cast, where X is the
//! number of players being attacked. Exile the top X cards of your library. Until end of turn, you
//! may cast spells from among those exiled cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::PLAYERS_BEING_ATTACKED;

/// "Spells you cast from exile this turn cost {X} less to cast, where X is the number of players
/// being attacked."
static CHEAPER: RuleChange = RuleChange::spell_costs(
    Players::You,
    Filter::InZone(Zone::Exile),
    SpellCost::LessBy(&PLAYERS_BEING_ATTACKED),
);

pub static CARD: CardDef = Printed::CommanderLiaraPortyr
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .where_x()
            .effect(&sequence(&[
                change_rule(&CHEAPER, Duration::EndOfTurn),
                exile(top_of_library_amount(&you(), &PLAYERS_BEING_ATTACKED)),
                permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN),
            ])),
    ])
    .card();
