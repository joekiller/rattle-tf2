//! Items made up for these tests, over a small file that is made up too.
use crate::*;
use keyvalues::parse;
use tf2_enum::{KillstreakTier, Killstreaker, Paint, Quality, Sheen, Spell, SpellSet, StrangePart, StrangePartSet, Wear};
use tf2_schema::{Schema, Texts};
use tf2_sku::SKU;

const FILE: &[u8] = br##"
"items_game"
{
    "prefabs"
    {
        "launcher"
        {
            "item_name" "#Launcher"  "item_slot" "primary"  "used_by_classes" { "soldier" "1" }
            "tags" { "can_deal_damage" "1"  "can_deal_gib_damage" "1" }
        }
        "painted" { "prefab" "launcher"  "static_attrs" { "paintkit_proto_def_index" "7" } }
    }
    "items"
    {
        "1"     { "item_name" "#Hat"  "item_slot" "head"  "capabilities" { "paintable" "1" } }
        "21"    { "item_slot" "primary"  "used_by_classes" { "pyro" "1" }  "tags" { "can_deal_damage" "1"  "is_flamethrower" "1" } }
        "24"    { "item_slot" "secondary"  "used_by_classes" { "spy" "1" }  "tags" { "can_deal_damage" "1" } }
        "29"    { "item_slot" "secondary"  "used_by_classes" { "medic" "1" } }
        "39"    { "item_slot" "secondary"  "used_by_classes" { "pyro" "1" }  "tags" { "can_deal_damage" "1" } }
        "1071"  { "item_slot" "melee"  "used_by_classes" { "scout" "1"  "engineer" "1" }  "tags" { "can_deal_damage" "1" } }
        "18"    { "prefab" "launcher" }
        "205"   { "prefab" "launcher" }
        "300"   { "item_name" "Plain name" }
        "301"   { "name" "nameless" }
        "400"   { "item_name" "#Crate"  "static_attrs" { "set supply crate series" "30" } }
        "500"   { "item_name" "#Kit"  "attributes" { "killstreak tier" { "value" "2" }  "tool target item" { "value" "205" } } }
        "15010" { "prefab" "painted" }
    }
    "attribute_controlled_attached_particles"
    {
        "cosmetic_unusual_effects" { "13" { "system" "a" }  "14" { "system" "b" }  "15" { "system" "c" }  "16" { "system" "d" } }
    }
}"##;

const TEXTS: &[u8] = br##""lang" { "Tokens" {
    "Hat" "Hat"  "Launcher" "Launcher"  "Crate" "Crate"  "Kit" "Kit"
    "Attrib_Particle13" "Fire"  "Attrib_Particle14" "Ice"  "Attrib_Particle15" "Fire"
    "9_7_field { field_number: 2 }" "Camo"  "9_8_field { field_number: 2 }" "Rainbow"  "9_9_field { field_number: 2 }" "Rainbow"
} }"##;

fn with_files(check: impl Fn(&Schema<'_>, &Names<'_>)) {
    let file = parse(FILE, false).ok().unwrap();
    let texts = parse(TEXTS, true).ok().unwrap();
    let schema = Schema::read(&file).ok().unwrap();
    let texts = Texts::read(&texts).unwrap();
    check(&schema, &Names::read(&schema, texts, texts).ok().unwrap());
}

fn float(defindex: u32, value: f32) -> Attribute {
    Attribute { defindex, value: Value::Bits(value.to_bits()) }
}

fn whole(defindex: u32, value: u32) -> Attribute {
    Attribute { defindex, value: Value::Bits(value) }
}

fn item(defindex: u32, quality: u32, attributes: Vec<Attribute>) -> Item {
    Item { defindex, quality, attributes, ..Item::new(1) }
}

fn code_of(item: &Item) -> Result<SKU, Unreadable> {
    let file = parse(FILE, false).ok().unwrap();
    let schema = Schema::read(&file).ok().unwrap();
    item.code(&schema.item(item.defindex).ok().unwrap().unwrap())
}

fn text_of(item: &Item) -> String {
    let code = code_of(item).unwrap();
    // The text is read back as the same code.
    assert_eq!(code.to_string().parse::<SKU>(), Ok(code));
    code.to_string()
}

fn look_of(code: &str) -> Look {
    let code = code.parse::<SKU>().unwrap();
    let file = parse(FILE, false).ok().unwrap();
    let texts = parse(TEXTS, true).ok().unwrap();
    let schema = Schema::read(&file).ok().unwrap();
    let texts = Texts::read(&texts).unwrap();
    let names = Names::read(&schema, texts, texts).ok().unwrap();
    names.look(&code)
}

#[test]
fn code_has_everything() {
    let mut full = item(205, 5, vec![
        float(134, 13.0), float(142, 7511618.0), whole(214, 77), float(725, 0.6), float(2013, 2008.0), float(2014, 7.0),
        float(2025, 3.0), float(2027, 1.0), float(2053, 1.0), whole(229, 100), float(380, 10.0), float(384, 87.0),
        whole(1007, 1), whole(1009, 1),
    ]);
    full.cannot_craft = true;
    let code = code_of(&full).unwrap();

    assert_eq!(code.quality, Quality::Unusual);
    assert_eq!((code.craftable, code.tradable, code.strange, code.australium, code.festivized), (false, true, true, true, true));
    assert_eq!((code.particle, code.craft_number, code.skin), (Some(13), Some(100), None));
    assert_eq!((code.paint, code.wear), (Some(Paint::IndubitablyGreen), Some(Wear::FieldTested)));
    assert_eq!((code.killstreak_tier, code.sheen, code.killstreaker), (Some(KillstreakTier::Professional), Some(Sheen::HotRod), Some(Killstreaker::HypnoBeam)));
    assert_eq!(code.spells, SpellSet::double(Spell::PumpkinBombs, Spell::Exorcism));
    assert_eq!(code.strange_parts, StrangePartSet::double(StrangePart::ScoutsKilled, StrangePart::Kills));
    assert_eq!(text_of(&full), "205;5;u13;uncraftable;australium;strange;w3;kt-3;festive;n100;p7511618;ks-7;ke-2008;sp-10;sp-87;pumpkinbombs;exorcism");
}

#[test]
fn schema_fills_in() {
    assert_eq!(text_of(&item(400, 6, vec![])), "400;6;c30");
    assert_eq!(text_of(&item(500, 6, vec![])), "500;6;kt-2;td-205");
    assert_eq!(text_of(&item(15010, 15, vec![float(725, 0.2)])), "15010;15;w1;pk7");
    // The item's own attributes win.
    assert_eq!(text_of(&item(400, 6, vec![float(187, 31.0)])), "400;6;c31");
    assert_eq!(text_of(&item(500, 6, vec![float(2012, 1.0), float(2025, 1.0)])), "500;6;kt-1;td-1");
    assert_eq!(text_of(&item(15010, 15, vec![whole(834, 9)])), "15010;15;pk9");
}

#[test]
fn recipes_have_an_output() {
    let part = |defindex, is_output, attributes| Attribute {
        defindex: if is_output { 2005 } else { 2000 },
        value: Value::Component(Component { defindex, quality: 6, quantity: 1, is_output, attributes }),
    };
    let fabricator = item(300, 6, vec![part(205, false, vec![]), part(500, true, vec![(2012, 18.0f32.to_bits())])]);

    assert_eq!(text_of(&fabricator), "300;6;td-18;od-500;oq-6");
    assert_eq!(text_of(&item(300, 6, vec![part(1, true, vec![])])), "300;6;od-1;oq-6");
}

#[test]
fn small_rules() {
    // The game shows a wear between two fifths as the higher one.
    assert_eq!(text_of(&item(18, 15, vec![float(725, 0.25)])), "18;15;w2");
    // An Unusual taunt's effect is stored as a whole number.
    assert_eq!(text_of(&item(1, 5, vec![whole(2041, 3001)])), "1;5;u3001");
    // The game shows no craft number above 100.
    assert_eq!(text_of(&item(1, 6, vec![whole(229, 101)])), "1;6");
    // A Strange item's own counter is nothing special.
    assert_eq!(text_of(&item(18, 11, vec![whole(214, 0)])), "18;11");
    let held = Item { cannot_trade: true, ..item(18, 6, vec![]) };
    assert_eq!(text_of(&held), "18;6;untradable");
    // It can be traded after this date.
    assert_eq!(text_of(&Item { attributes: vec![whole(211, 1_900_000_000)], ..held }), "18;6");
    // Of two of one kind, the first counts.
    assert_eq!(text_of(&item(1, 5, vec![float(134, 14.0), float(134, 13.0)])), "1;5;u14");
}

#[test]
fn says_what_it_cannot_read() {
    assert_eq!(code_of(&item(18, 99, vec![])), Err(Unreadable::Quality));
    assert_eq!(code_of(&item(18, 6, vec![float(134, 13.5)])), Err(Unreadable::Attribute(134)));
    assert_eq!(code_of(&item(18, 6, vec![float(142, 1.0)])), Err(Unreadable::Attribute(142)));
    assert_eq!(code_of(&item(18, 6, vec![float(380, 10.0), float(382, 10.0)])), Err(Unreadable::TooMany));
    assert_eq!(code_of(&item(18, 6, vec![float(1004, 1.0), whole(1006, 1), whole(1007, 1)])), Err(Unreadable::TooMany));
}

#[test]
fn one_name_is_one_look() {
    assert_eq!(look_of("205;11;kt-3").item, 18);
    assert_eq!(look_of("205;11;kt-3;ks-1;ke-2002;sp-10"), look_of("18;11;kt-3"));
    assert_eq!(look_of("1;5;u15").effect, Some(13));
    assert_eq!(look_of("1;5;u15"), look_of("1;5;u13;festive;p7511618;n5"));
    assert_ne!(look_of("1;5;u14"), look_of("1;5;u13"));
    // An effect without a name is itself.
    assert_eq!(look_of("1;5;u16").effect, Some(16));
    assert_eq!(look_of("205;15;pk9").war_paint, Some(8));
    // Not an item, and one with no name
    assert_eq!((look_of("-100;6").item, look_of("301;6").item), (-100, 301));
}

#[test]
fn folds_the_quality() {
    let painted = look_of("205;15;w3;pk7;strange");
    assert_eq!((painted.quality, painted.strange, painted.wear), (Quality::DecoratedWeapon, true, Some(Wear::FieldTested)));
    assert_eq!(look_of("205;5;w3;pk7;strange"), painted);
    assert_eq!(look_of("205;11;w3;pk7"), painted);
    // Those of the 15000s are painted, whatever else is said of them.
    assert_eq!(look_of("15010;6").quality, Quality::DecoratedWeapon);
    assert_eq!(look_of("18;11;strange"), look_of("18;11"));
    // A glitched Strange Unique or Strange Normal is an item of its own.
    assert_eq!((look_of("18;6;strange").quality, look_of("18;6;strange").strange), (Quality::Unique, true));
    assert_eq!((look_of("18;0;strange").quality, look_of("18;0;strange").strange), (Quality::Normal, true));
    for glitched in ["18;6;strange", "18;0;strange"] {
        for other in ["18;11", "18;6", "18;0"] {
            assert_ne!(look_of(glitched), look_of(other));
        }
    }
    assert_eq!((look_of("1;5;strange").quality, look_of("1;5;strange").strange), (Quality::Unusual, true));
    // Only a painted weapon has a wear.
    assert_eq!(look_of("18;6;w3").wear, None);
    // A recipe is known by what it is for, or else by what it makes.
    assert_eq!((look_of("300;6;td-205;od-500").target, look_of("300;6;od-205").target), (Some(18), Some(18)));
}

#[test]
fn finds_problems() {
    with_files(|schema, names| {
        let problems = |code: &str| problems(&code.parse::<SKU>().unwrap(), schema, names).ok().unwrap();
        assert!(problems("1;5;u13;p7511618").is_empty());
        assert_eq!(problems("2;6"), [Problem::NoSuchItem]);
        assert_eq!(problems("-1;6"), [Problem::NoSuchItem]);
        assert_eq!(problems("18;5;u16;p7511618;pk1;td-2;od-3"), [
            Problem::NotPaintable, Problem::NoSuchEffect, Problem::NoSuchWarPaint, Problem::NoSuchTarget, Problem::NoSuchOutput,
        ]);
    });
}

#[test]
fn finds_spells_that_cannot_meet() {
    let paint = Spell::DieJob;
    let steps = Spell::HeadlessHorseshoes;
    let (voices, bombs, fire, exorcism) = (Spell::VoicesFromBelow, Spell::PumpkinBombs, Spell::HalloweenFire, Spell::Exorcism);
    let good = [(paint, steps), (paint, voices), (steps, voices), (exorcism, bombs), (exorcism, fire)];
    let bad = [
        (bombs, fire), (paint, exorcism), (paint, bombs), (paint, fire), (steps, exorcism), (steps, bombs), (steps, fire), (voices, exorcism),
        (voices, bombs), (voices, fire), (paint, Spell::SinisterStaining), (steps, Spell::TeamSpiritFootprints), (exorcism, exorcism),
    ];
    for (a, b) in good {
        assert!(can_meet(a, b) && can_meet(b, a), "{a:?} {b:?}");
    }
    for (a, b) in bad {
        assert!(!can_meet(a, b) && !can_meet(b, a), "{a:?} {b:?}");
    }
    with_files(|schema, names| {
        let problems = |spells| problems(&SKU { spells, ..SKU::new(18, Quality::Unique) }, schema, names).ok().unwrap();
        assert!(problems(SpellSet::new()).is_empty());
        assert!(problems(SpellSet::single(Spell::PumpkinBombs)).is_empty());
        assert!(problems(SpellSet::double(Spell::Exorcism, Spell::PumpkinBombs)).is_empty());
        assert_eq!(problems(SpellSet::double(Spell::HalloweenFire, Spell::PumpkinBombs)), [Problem::SpellsDontMeet, Problem::SpellDoesntFit]);
        assert_eq!(problems(SpellSet::double(Spell::DieJob, Spell::Exorcism)), [Problem::SpellsDontMeet, Problem::SpellDoesntFit]);
    });
}

#[test]
fn finds_spells_that_do_not_fit() {
    let (cosmetic, bombs, fire, exorcism) =
        ([Spell::DieJob, Spell::HeadlessHorseshoes, Spell::VoicesFromBelow], Spell::PumpkinBombs, Spell::HalloweenFire, Spell::Exorcism);
    // Hat, Rocket Launcher, Flame Thrower, Revolver, Medi Gun, Flare Gun and Golden Frying Pan, with the weapons' spells that go on each
    let items: [(i32, &[Spell]); 7] =
        [(1, &[]), (18, &[exorcism, bombs]), (21, &[exorcism, fire]), (24, &[exorcism]), (29, &[]), (39, &[exorcism]), (1071, &[exorcism, bombs])];
    with_files(|schema, names| {
        for (defindex, fitting) in items {
            let problems = |spell| problems(&SKU { spells: SpellSet::single(spell), ..SKU::new(defindex, Quality::Unique) }, schema, names).ok().unwrap();
            for spell in cosmetic {
                assert_eq!(problems(spell).is_empty(), defindex == 1, "{defindex} {spell:?}");
            }
            for spell in [bombs, fire, exorcism] {
                assert_eq!(problems(spell).is_empty(), fitting.contains(&spell), "{defindex} {spell:?}");
            }
        }
        // What is no item gets just one warning.
        let missing = SKU { spells: SpellSet::single(bombs), ..SKU::new(2, Quality::Unique) };
        assert_eq!(problems(&missing, schema, names).ok().unwrap(), [Problem::NoSuchItem]);
    });
}
