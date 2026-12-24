use super::*;
use crate::effect::Players;
use crate::filter::Filter;

/// A description of a game names a rule change in words made from what it says: those
/// a save holds for the three shapes the first cards with one wrote.
#[test]
fn a_rule_change_is_named_in_the_words_saves_hold() {
    let change = |players, what, when| {
        RuleChange {
            players,
            what,
            when,
        }
        .words()
    };
    let this = Governed::ActivateLoyaltyAbilities(Objects::This);
    assert_eq!(
        change(
            Players::EachOpponent,
            Governed::CastSpells(Filter::Any),
            When::OnlyAsSorcery
        ),
        "casting spells only when they could cast a sorcery"
    );
    assert_eq!(
        change(
            Players::You,
            Governed::CastSpells(Filter::Types(Types::SORCERY)),
            When::AsInstant
        ),
        "casting sorceries as though they had flash"
    );
    assert_eq!(
        change(Players::You, this, When::AsInstant),
        "with loyalty abilities to activate at instant speed"
    );
    assert_eq!(
        change(Players::You, Governed::Block(Objects::This), When::Never),
        "with creatures that can't block"
    );
}
