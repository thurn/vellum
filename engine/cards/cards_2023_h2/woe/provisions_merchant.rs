// Generated from the card store by `just card header`: notes go below the end marker.
//! Provisions Merchant {2}{G}{G}
//! Creature — Beast Peasant, 3/3
//!
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! Whenever this creature attacks, you may sacrifice a Food. If you do, attacking creatures get
//! +1/+1 and gain trample until end of turn.
// End of the generated card header.
// Phase draft 829adc7a2190: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::ProvisionsMerchant
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        whenever_attacks(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Subtype(Subtype::Food), 1),
            ),
            if_then(
                Condition::Did,
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ])),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card()
    .creating(&[&FOOD]);
