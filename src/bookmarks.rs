//! JEI's bookmarks: A over a stack (a screen slot, the panel, the recipe window) bookmarks it or takes it away. The
//! bar sits at the screen's top left, two columns of twelve: left click opens a stack's recipes, right click its
//! uses, Shift-click or the middle button takes it away, and dragging one onto another moves it there. Kept in
//! `config/jei/bookmarks.txt` (the fork's `config_files`), one id a line.

use crate::state::{Jei, Target, inside};
use crate::view::Focus;
use mod_api::*;

const FILE: &str = "jei/bookmarks.txt";
const ROWS: usize = 12;
const COLUMNS: usize = 2;

/// The built-in JEI's file (Sunrise main until #7998): read once to carry its bookmarks over, never written.
const BUILTIN_FILE: &str = "jei/bookmarks.json";

pub(crate) fn load(jei: &mut Jei, host: &dyn Host) {
    // Read once the item index has the ids: read before it, every line failed its lookup, the bar came up empty and
    // the next save wrote the empty list over the file.
    if jei.bookmarks_loaded || jei.ids.is_empty() {
        return;
    }
    jei.bookmarks_loaded = true;
    let path = host.config_dir().join(FILE);
    if !path.exists() {
        // A world that used the built-in JEI: its bookmarks come over (items, recipes and fluids) and are kept in
        // this file from then on. The built-in's file stays as it was.
        if let Ok(text) = std::fs::read_to_string(host.config_dir().join(BUILTIN_FILE)) {
            let (items, recipes) = from_builtin(&jei.ids, &text);
            if !items.is_empty() {
                jei.bookmarks = items;
                jei.bookmark_recipes = recipes;
                jei.actions.push(crate::state::Action::SaveBookmarks);
            }
        }
        return;
    }
    if let Ok(bytes) = std::fs::read(&path) {
        // `<item id>` a line, or `<item id>\t<recipe id>` for a recipe bookmark.
        let (items, recipes): (Vec<ItemKey>, Vec<String>) = String::from_utf8_lossy(&bytes)
            .lines()
            .filter_map(|l| {
                let (id, recipe) = l.trim().split_once('\t').unwrap_or((l.trim(), ""));
                Some((*jei.ids.get(id.trim())?, recipe.trim().to_owned()))
            })
            .unzip();
        jei.bookmarks = items;
        jei.bookmark_recipes = recipes;
    }
}

/// The built-in JEI's `bookmarks.json` (`[{"kind":"item","id":..}, {"kind":"recipe","recipe_type":..,"recipe_id":..,
/// "output_item":..}, {"kind":"fluid","id":..}]`) as bookmarks here, in order; unknown items are left out.
fn from_builtin(ids: &std::collections::HashMap<String, ItemKey>, text: &str) -> (Vec<ItemKey>, Vec<String>) {
    let Ok(serde_json::Value::Array(list)) = serde_json::from_str::<serde_json::Value>(text) else {
        return (Vec::new(), Vec::new());
    };
    list.iter()
        .filter_map(|b| {
            let s = |k: &str| b.get(k).and_then(serde_json::Value::as_str);
            match s("kind")? {
                "item" => Some((*ids.get(s("id")?)?, String::new())),
                "recipe" => Some((*ids.get(s("output_item")?)?, s("recipe_id")?.to_owned())),
                "fluid" => Some((
                    *ids.get("minecraft:bucket").or_else(|| ids.values().next())?,
                    format!("{}{}", crate::state::FLUID_BOOKMARK, s("id")?),
                )),
                _ => None,
            }
        })
        .unzip()
}

pub(crate) fn save(jei: &Jei, host: &dyn Host) {
    let text: String = jei
        .bookmarks
        .iter()
        .enumerate()
        .map(|(i, k)| match jei.bookmark_recipes.get(i).filter(|r| !r.is_empty()) {
            Some(r) => format!("{}\t{r}\n", k.id(host).unwrap_or_default()),
            None => format!("{}\n", k.id(host).unwrap_or_default()),
        })
        .collect();
    let path = host.config_dir().join(FILE);
    if let Err(e) = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&path, text.as_bytes())) {
        eprintln!("[jei] bookmarks not saved: {e:?}");
    }
}

/// The bar's place: left of the screen's window, from the top.
/// As [`rect_at`], moved left past the screen's extra areas (a mod's side buttons left of its window). The bar's own
/// area from last frame is among them and is skipped.
pub(crate) fn rect(jei: &Jei, screen: [f32; 4], areas: &[[f32; 4]]) -> Option<[f32; 4]> {
    let mut r = rect_at(jei, screen)?;
    let own = jei.bar_rect;
    for _ in 0..8 {
        let Some(a) = areas.iter().filter(|a| Some(**a) != own).find(|a| crate::extra_areas::overlaps(r, **a)) else { break };
        let x = (a[0] - r[2] - 2.0).floor();
        if x < 2.0 {
            break;
        }
        r[0] = x;
    }
    Some(r)
}

fn rect_at(jei: &Jei, screen: [f32; 4]) -> Option<[f32; 4]> {
    if jei.bookmarks.is_empty() || !jei.show_bar {
        return None;
    }
    let n = jei.bookmarks.len().min(ROWS * COLUMNS);
    // Filled row by row, left to right.
    let cols = n.min(COLUMNS);
    let rows = n.div_ceil(COLUMNS).min(ROWS);
    let w = cols as f32 * 18.0;
    // Anchored at the screen's left edge, filling to the right (the user's choice, 2026-11-27).
    let _ = screen;
    let x = 2.0;
    Some([x, 4.0, w, rows as f32 * 18.0])
}

pub(crate) fn draw(jei: &mut Jei, _host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
    let Some(r) = jei.bar_rect else { return };
    for (i, item) in jei.bookmarks.iter().take(ROWS * COLUMNS).enumerate() {
        // Bare items, no slot frame (as JEI's bookmark list).
        let at = [r[0] + (i % COLUMNS) as f32 * 18.0, r[1] + (i / COLUMNS) as f32 * 18.0];
        if jei.dragging == Some(i) {
            continue;
        }
        match jei.bookmark_fluid(i) {
            Some(fluid) => {
                let _ = draw.fluid(fluid, [at[0] + 1.0, at[1] + 1.0], 16.0);
            }
            None => {
                let _ = draw.item(*item, [at[0] + 1.0, at[1] + 1.0], 16.0);
            }
        }
        // A recipe bookmark: a small corner mark, as JEI marks a bookmarked recipe's output.
        if jei.bookmark_fluid(i).is_none() && jei.bookmark_recipes.get(i).is_some_and(|r| !r.is_empty()) {
            draw.fill([at[0] + 1.0, at[1] + 1.0, 4.0, 1.0], 0xFFFF_D040);
            draw.fill([at[0] + 1.0, at[1] + 1.0, 1.0, 4.0], 0xFFFF_D040);
        }
        let cell = [at[0], at[1], 18.0, 18.0];
        if inside(cell, mouse) {
            draw.fill([at[0] + 1.0, at[1] + 1.0, 16.0, 16.0], 0x80FF_FFFF);
        }
        jei.targets.push((cell, Target::Bookmark(i)));
    }
    if let Some(i) = jei.dragging
        && let Some(item) = jei.bookmarks.get(i)
    {
        match jei.bookmark_fluid(i) {
            Some(fluid) => {
                let _ = draw.fluid(fluid, [mouse[0] - 8.0, mouse[1] - 8.0], 16.0);
            }
            None => {
                let _ = draw.item(*item, [mouse[0] - 8.0, mouse[1] - 8.0], 16.0);
            }
        }
    }
}

/// A press on the bar: true when it took it.
pub(crate) fn press(jei: &mut Jei, at: [f32; 2], button: i32, shift: bool) -> bool {
    let Some(Target::Bookmark(i)) = jei.target_at(at) else { return false };
    let Some(focus) = jei.bookmark_focus(i) else { return false };
    if shift || button == 2 {
        jei.remove_bookmark(i);
        jei.actions.push(crate::state::Action::SaveBookmarks);
    } else if button == 0 {
        // Left: wait for the release; a drag onto another bookmark moves it there, else it opens the recipes.
        jei.dragging = Some(i);
    } else {
        // Right: the item's uses (a recipe bookmark: its recipe).
        let uses = matches!(focus, Focus::Item(_) | Focus::Fluid(_));
        jei.open(focus, uses);
    }
    true
}

pub(crate) fn release(jei: &mut Jei, at: [f32; 2]) -> bool {
    let Some(from) = jei.dragging.take() else { return false };
    let to = match jei.target_at(at) {
        Some(Target::Bookmark(j)) => Some(j),
        _ => None,
    };
    match to {
        Some(j) if j != from => {
            jei.bookmark_recipes.resize(jei.bookmarks.len(), String::new());
            let item = jei.bookmarks.remove(from);
            let recipe = jei.bookmark_recipes.remove(from);
            let to = j.min(jei.bookmarks.len());
            jei.bookmarks.insert(to, item);
            jei.bookmark_recipes.insert(to, recipe);
            jei.actions.push(crate::state::Action::SaveBookmarks);
        }
        Some(_) => {
            if let Some(focus) = jei.bookmark_focus(from) {
                jei.open(focus, false);
            }
        }
        None => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_builtin_bookmarks_file_comes_over_in_order_with_fluids_and_without_unknown_items() {
        let k = |n| mod_api::__private::parts_installation::item_key(n);
        let ids: std::collections::HashMap<String, ItemKey> =
            [("minecraft:stone".to_owned(), k(1)), ("minecraft:crafting_table".to_owned(), k(2)), ("minecraft:bucket".to_owned(), k(3))]
                .into_iter()
                .collect();
        let json = r#"[
            {"kind":"item","id":"minecraft:stone"},
            {"kind":"fluid","id":"minecraft:water","amount":1000},
            {"kind":"recipe","recipe_type":"minecraft:crafting","recipe_id":"minecraft:crafting_table","output_item":"minecraft:crafting_table"},
            {"kind":"item","id":"othermod:gone"}
        ]"#;
        let (items, recipes) = from_builtin(&ids, json);
        assert_eq!(items, vec![k(1), k(3), k(2)]);
        assert_eq!(recipes, vec![String::new(), "fluid:minecraft:water".to_owned(), "minecraft:crafting_table".to_owned()]);
        assert_eq!(from_builtin(&ids, "not json"), (Vec::new(), Vec::new()));
    }
}
