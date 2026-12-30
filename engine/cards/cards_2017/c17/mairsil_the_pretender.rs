// Generated from the card store by `just card header`: notes go below the end marker.
//! Mairsil, the Pretender {1}{U}{B}{R}
//! Legendary Creature — Human Wizard, 4/4
//!
//! When Mairsil enters, you may exile an artifact or creature card from your hand or graveyard and
//! put a cage counter on it.
//! Mairsil has all activated abilities of all cards you own in exile with cage counters on them.
//! You may activate each of those abilities only once each turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_CREATURE: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE));

/// Any card with a cage counter that Mairsil's controller owns, whichever permanent exiled it. A
/// player who takes control of Mairsil lends their own cards.
static LENT: Lent = Lent {
    from: LentFrom::Exile(Filter::All(&[
        Filter::Owned(&Players::You),
        with_counter(CounterKind::Cage),
    ])),
    which: Lends::ActivatedOnceEachTurn,
};

static HAS_THEIR_ABILITIES: LayerSpec = LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[Modification::Lend(&LENT)],
};

pub static CARD: CardDef = Printed::MairsilThePretender
    .abilities(&[
        when_enters(&sequence(&[
            may_choose(
                you(),
                Objects::And(
                    &cards_in(Zone::Hand, &Players::You, ARTIFACT_OR_CREATURE),
                    &cards_in(Zone::Graveyard, &Players::You, ARTIFACT_OR_CREATURE),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            add_counters(those(), CounterKind::Cage, 1),
        ])),
        Ability::static_ability(&HAS_THEIR_ABILITIES),
    ])
    .card();
