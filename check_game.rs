//! Compares the tables of `tf2_enum` with the game's own files, and checks what the proofs of `tf2_item` ask of those.
//!
//! Usage: `./check.sh GAME`, where `GAME` is the folder `tf` of the game, or any other with `scripts/items/items_game.txt` and
//! `resource/tf_english.txt` and `resource/tf_proto_obj_defs_english.txt`.
//!
//! Flow: read both files with `tf2_schema` -> for each table make rows of a number and a text, once from the enum and once from the file
//! -> print the rows that only one of them has. The reading and `differences` are proved, and this program is not: which rows it makes is
//! for you to read here. It is plain Rust, since it opens files.

use std::fmt::Display;
use std::process::ExitCode;
use tf2_enum::prelude::*;
use tf2_enum::{Rarity, StockWeapon};
use tf2_item::{can_have, Names};
use tf2_schema::{differences, utf8, whole_number, Difference, Item, Row, Schema, Texts};

type Rows = Vec<(u32, String)>;

fn show(text: &[u8]) -> String {
    String::from_utf8_lossy(text).into_owned()
}

/// The rows of an enum whose variants have numbers.
fn numbered<E: IntoEnumIterator + Into<u32> + Display>() -> Rows {
    E::iter().map(|it| (it.into(), it.to_string())).collect()
}

fn rows(table: &Rows) -> Vec<Row<'_>> {
    table.iter().map(|(number, name)| Row { number: *number, name: name.as_bytes() }).collect()
}

struct Checks {
    wrong: usize,
}

impl Checks {
    fn compare(&mut self, table: &str, ours: Rows, game: Rows) {
        let (ours, game) = (rows(&ours), rows(&game));
        let found = differences(&ours, &game);
        println!("{} {table}: {} rows, {} in the game", if found.is_empty() { "same  " } else { "DIFFER" }, ours.len(), game.len());
        for difference in &found {
            let (whose, row) = match difference {
                Difference::OnlyFirst(row) => ("ours", row),
                Difference::OnlySecond(row) => ("game", row),
            };
            println!("         only {whose}: {} {}", row.number, show(row.name));
        }
        self.wrong += found.len();
    }
}

fn main() -> ExitCode {
    let game = std::env::args().nth(1).expect("give the game's folder tf");
    let read = |file: &str| std::fs::read(format!("{game}/{file}")).unwrap_or_else(|error| panic!("{file}: {error}"));

    let file = read("scripts/items/items_game.txt");
    let document = keyvalues::parse(&file, false).ok().expect("items_game.txt is no KeyValues text");
    let schema = Schema::read(&document).expect("items_game.txt has no items_game");
    let english = utf8(&read("resource/tf_english.txt")).expect("tf_english.txt has half a character at its end");
    let english = keyvalues::parse(&english, true).ok().expect("tf_english.txt is no KeyValues text");
    let texts = Texts::read(&english).expect("tf_english.txt has no texts");

    let named = |name: &[u8]| texts.named(name).map_or_else(|| show(name), show);
    let text = |name: &[u8]| texts.get(name).map_or_else(|| show(name), show);
    let items: Vec<Item> = schema.defindexes().into_iter().map(|id| schema.item(id).expect("prefabs in a circle").unwrap()).collect();
    println!("{} items, {} effects, {} attributes", items.len(), schema.effects().len(), schema.attributes().len());
    let mut checks = Checks { wrong: 0 };

    // Names for numbers
    let named_rows = |rows: Vec<Row>| -> Rows { rows.iter().map(|row| (row.number, named(row.name))).collect() };
    checks.compare("Quality", numbered::<Quality>(), named_rows(schema.values(b"qualities")));
    // The file also has `default` 0, `unusual` 99 and `any` 100, which are no grades.
    let mut rarities = schema.values(b"rarities");
    rarities.retain(|row| (1..=6).contains(&row.number));
    // The game's code counts them from AE_RARITY_COMMON, 17.
    checks.compare("Rarity", numbered::<Rarity>(), rarities.iter().map(|row| (row.number + 16, show(row.name))).collect());
    let grade = |row: &Row| {
        let section = schema.section(b"rarities").unwrap();
        let Some(keyvalues::Item::Block(keys)) = section.get(row.name) else { unreachable!() };
        let Some(keyvalues::Item::Text(name)) = keys.get(b"loc_key") else { return (row.number, String::new()) };
        (row.number, named(name))
    };
    checks.compare("Grade", numbered::<Grade>(), rarities.iter().map(grade).collect());
    let lookup = |table: &[u8]| -> Rows { schema.string_lookup(table).iter().map(|row| (row.number, text(row.name))).collect() };
    checks.compare("PaintSpell", numbered::<PaintSpell>(), lookup(b"SPELL: set item tint RGB"));
    checks.compare("FootprintsSpell", numbered::<FootprintsSpell>(), lookup(b"SPELL: set Halloween footstep type"));
    // These two have no table in the file, only texts such as `Attrib_KillStreakEffect2002`, where 0 is none.
    let from_texts = |start: &str| -> Rows {
        (1..10_000).filter_map(|id| Some((id, show(texts.named(format!("{start}{id}").as_bytes())?)))).collect()
    };
    checks.compare("Sheen", numbered::<Sheen>(), from_texts("Attrib_KillStreakIdleEffect"));
    checks.compare("Killstreaker", numbered::<Killstreaker>(), from_texts("Attrib_KillStreakEffect"));

    // Scores and their ranks
    let scores = schema.score_types();
    checks.compare("KillEaterScoreType", numbered::<KillEaterScoreType>(),
        scores.iter().map(|kind| (kind.id, kind.type_name.map_or_else(String::new, &named))).collect());
    checks.compare("ItemLevel of each score", KillEaterScoreType::iter().map(|kind| (kind.into(), kind.item_level().to_string())).collect(),
        scores.iter().map(|kind| (kind.id, kind.level_data.map_or("KillEaterRank".to_string(), show))).collect());
    let lists = schema.levels();
    for table in ItemLevel::iter() {
        let ours = table.levels().iter().map(|level| (level.level, format!("{} {}", level.required_score, level.name))).collect();
        let name = table.to_string();
        let mut game = Vec::new();
        for list in lists.iter().filter(|list| show(list.name) == name) {
            let section = schema.section(b"item_levels").unwrap();
            let Some(keyvalues::Item::Block(ranks)) = section.get(list.name) else { unreachable!() };
            for level in &list.levels {
                let Some(keyvalues::Item::Block(rank)) = ranks.get(level.level.to_string().as_bytes()) else { unreachable!() };
                let rank = match rank.get(b"rank_name") {
                    Some(keyvalues::Item::Text(rank)) => named(rank),
                    _ => named(format!("{name}{}", level.level).as_bytes()),
                };
                game.push((level.level, format!("{} {rank}", level.score.map_or("none".to_string(), |score| score.to_string()))));
            }
        }
        checks.compare(&format!("ItemLevel {name}"), ours, game);
    }
    checks.compare("ItemLevel, all tables", ItemLevel::iter().map(|table| (0, table.to_string())).collect(),
        lists.iter().map(|list| (0, show(list.name))).collect());

    // Items
    let name = |item: &Item| item.text(b"item_name").map_or_else(String::new, &text);
    checks.compare("StrangePart", StrangePart::iter().map(|part| (part.defindex(), format!("{} {}", part.score_type(), part.strange_part_name()))).collect(),
        items.iter().filter_map(|item| Some((item.defindex, format!("{} {}", item.number(b"strange part new counter ID")?, name(item))))).collect());
    let paint = |item: &Item| {
        if item.keys.inside(b"tool").text(b"type") != Some(b"paint_can") { return None }
        let first = item.number(b"set item tint RGB")?;
        let second = item.number(b"set item tint RGB 2").unwrap_or(first);
        Some((item.defindex, format!("{first:06X} {second:06X} {}", name(item))))
    };
    checks.compare("Paint", Paint::iter().map(|paint| (paint.defindex(), format!("{:06X} {:06X} {paint}", paint.colors().0, paint.colors().1))).collect(),
        items.iter().filter_map(paint).collect());
    // One row for each weapon and class that has it, by the class's number. Several items can be one weapon.
    let mut ours = Vec::new();
    let mut game = Vec::new();
    for weapon in StockWeapon::iter() {
        for &class in weapon.used_by_classes() {
            // `item_slot` gives one slot for all classes, and its comment names this exception.
            let slot = if weapon == StockWeapon::Shotgun && class == Class::Engineer { ItemSlot::Primary } else { weapon.item_slot() };
            ours.push((class.into(), format!("{weapon}, {slot}")));
        }
        for &defindex in weapon.defindexes() {
            let Some(item) = items.iter().find(|item| item.defindex == defindex) else {
                game.push((defindex, format!("{weapon} is no item")));
                continue;
            };
            let used = item.keys.inside(b"used_by_classes");
            for class in Class::iter() {
                // The text is `1`, or the slot if that isn't the same for each class.
                if let Some(slot) = used.text(class.to_string().as_bytes()) {
                    let slot = if slot == b"1" { item.text(b"item_slot").unwrap_or(b"none") } else { slot };
                    game.push((class.into(), format!("{weapon}, {}", show(slot))));
                }
            }
        }
    }
    game.sort();
    game.dedup();
    checks.compare("StockWeapon by class", ours, game);

    // Which items each spell goes on. Every spell was a tool whose `required_tags` an item had to have, all of them. A tag that starts with
    // `auto__` is made from the item's slot, classes or capabilities. One row for each item, with the
    // attributes of its spells.
    let tagged = |item: &Item, tag: &str| {
        let is_on = |block: &[u8], name: &str| item.keys.inside(block).text(name.as_bytes()).is_some();
        if let Some(class) = tag.strip_prefix("auto__class_") { return is_on(b"used_by_classes", class) }
        if let Some(name) = tag.strip_prefix("auto__cap_") { return item.can(name.as_bytes()) }
        // Hats are in the slot `head` in the file, and the game counts it as `misc`.
        let Some(slot) = tag.strip_prefix("auto__slot_") else { return is_on(b"tags", tag) };
        item.text(b"item_slot").is_some_and(|other| other == slot.as_bytes() || slot == "misc" && other == b"head")
    };
    // Three marks for cheaters are for no class, so no voice goes on them. `can_have` doesn't look for that.
    let is_used = |item: &&Item| !item.keys.inside(b"used_by_classes").names().is_empty();
    let mut allowed = Vec::new();
    for tool in &items {
        let usage = tool.keys.inside(b"tool").inside(b"usage");
        let attributes: Vec<String> = usage.inside(b"attributes").names().into_iter().map(show).collect();
        let Some(attribute) = schema.attributes().iter().find(|attribute| attribute.name.is_some_and(|name| attributes.contains(&show(name)))).map(|it| it.defindex) else { continue };
        if !show(tool.text(b"name").unwrap_or(b"")).starts_with("Halloween Spell") { continue }
        // Paint spells asked for a cosmetic that can be painted, and some that have one can't be painted today. So the slot stands for it here.
        let tags: Vec<String> = usage.inside(b"required_tags").names().into_iter().map(show)
            .map(|tag| if tag == "auto__cap_paintable" { "auto__slot_misc".to_string() } else { tag }).collect();
        allowed.extend(items.iter().filter(is_used).filter(|item| tags.iter().all(|tag| tagged(item, tag))).map(|item| (item.defindex, attribute)));
    }
    let ours: Vec<(u32, u32)> = items.iter().filter(is_used)
        .flat_map(|item| Spell::iter().filter(|&spell| can_have(item, spell)).map(|spell| (item.defindex, spell.attribute_defindex()))).collect();
    let by_item = |mut pairs: Vec<(u32, u32)>| -> Rows {
        pairs.sort();
        pairs.dedup();
        pairs.chunk_by(|a, b| a.0 == b.0).map(|same| (same[0].0, same.iter().map(|pair| pair.1.to_string()).collect::<Vec<_>>().join(" "))).collect()
    };
    checks.compare("can_have, spells by item", by_item(ours), by_item(allowed));

    // A number that the library can't take would be left out above without a word, so count those.
    let is_odd = |item: &Item| item.attribute(b"set item tint RGB").is_some_and(|value| whole_number(value).is_none());
    let odd = items.iter().filter(|item| is_odd(item)).count();
    println!("{odd} items have a color that is no whole number");

    // `lemmas/Looks.antt` in tf2_item proves that a look's own look is itself, if no number is there twice and no unpainted item shares its name
    // with an earlier one from the 15000s, which are all painted.
    let war_paints = utf8(&read("resource/tf_proto_obj_defs_english.txt")).expect("the war paints' file has half a character at its end");
    let war_paints = keyvalues::parse(&war_paints, true).ok().expect("the war paints' file is no KeyValues text");
    let war_paints = Texts::read(&war_paints).expect("the war paints' file has no texts");
    let names = Names::read(&schema, texts, war_paints).expect("an item's prefabs go in a circle");
    let twice = |mut numbers: Vec<u32>| {
        let all = numbers.len();
        numbers.sort();
        numbers.dedup();
        all - numbers.len()
    };
    let painted = |number: i64| (15000..16000).contains(&number);
    let unlucky = schema.defindexes().into_iter().filter(|&number| !painted(number.into()) && painted(names.first_item(number as i32))).count();
    let counts = [
        ("items are there twice", twice(schema.defindexes())),
        ("effects are there twice", twice(schema.effects().iter().map(|effect| effect.id).collect())),
        ("war paints are there twice", twice(war_paints.war_paints().iter().map(|row| row.number).collect())),
        ("unpainted items share a name with an earlier painted one", unlucky),
    ];
    for (what, count) in counts {
        println!("{count} {what}");
        checks.wrong += count;
    }

    println!("{} differences", checks.wrong);
    if checks.wrong == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
