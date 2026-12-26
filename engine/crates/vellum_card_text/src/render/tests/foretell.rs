//! What cards say of foretell: Karfell Harbinger's and Niko Defies Destiny's mana, Cosmos Charger's
//! sentence of two rules, and Alrund's count.

use super::render_ability;
use crate::prelude::*;

static ONE: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::FORETELL),
    rider: None,
};
static SEVERAL: ManaRestriction = ManaRestriction {
    cast: Filter::HasForetell,
    ..ONE
};

#[test]
fn mana_for_foretelling_renders_as_its_oracle_text() {
    let one = Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&ONE);
    assert_eq!(
        render_ability(&one),
        "{T}: Add {U}. Spend this mana only to foretell a card from your hand or cast an instant \
         or sorcery spell."
    );
    let several = Ability::tap_for_mana(ManaSet::of(ManaColor::Blue, 2)).spent_only(&SEVERAL);
    assert_eq!(
        render_ability(&several),
        "{T}: Add {U}{U}. Spend this mana only to foretell cards or cast spells that have foretell."
    );
}

#[test]
fn a_count_of_two_kinds_of_card_says_the_change_once() {
    static IN_HAND: Amount = Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any));
    static FORETOLD: Amount = Amount::Count(&Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[Filter::Foretold, Filter::Owned(&Players::You)]),
    });
    static BOTH: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[
            Modification::plus_pt_by(&IN_HAND, &IN_HAND),
            Modification::plus_pt_by(&FORETOLD, &FORETOLD),
        ],
    };
    let text = render_ability(&Ability::static_ability(&BOTH));
    assert!(
        text.ends_with(
            " gets +1/+1 for each card in your hand and each foretold card you own in exile."
        ),
        "{text}"
    );
}
