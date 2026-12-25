// Generated from the card store by `just card header`: notes go below the end marker.
//! Alirios, Enraptured {2}{U}
//! Legendary Creature — Human, 2/3
//!
//! Alirios enters tapped.
//! Alirios doesn't untap during your untap step if you control a Reflection.
//! When Alirios enters, create a 3/2 blue Reflection creature token.
// End of the generated card header.
// Provisional (unread fc5b7569d1b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Alirios, Enraptured
static REFLECTION: CardDef = Token::ReflectionToken.card();

pub static CARD: CardDef = Printed::AliriosEnraptured
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Reflection),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        when_enters(&create_tokens(you(), &REFLECTION, 1)),
    ])
    .card()
    .creating(&[&REFLECTION]);
