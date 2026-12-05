//! Java JEI's recipe click areas on vanilla screens (`VanillaPlugin.registerGuiHandlers`): the arrow of a crafting
//! table, the player's 2x2 grid, a furnace, a smoker, a blast furnace, a brewing stand, an anvil and a smithing table.
//! A left click there shows that station's categories; hovering shows "Show Recipes".

use mod_api::ScreenView;

/// (menu type, area relative to the screen's top left `[x, y, w, h]`, categories in tab order), as Java JEI 1.21.
const AREAS: &[(&str, [f32; 4], &[&str])] = &[
    ("minecraft:crafting", [88.0, 32.0, 28.0, 23.0], &["minecraft:crafting"]),
    ("inventory", [137.0, 29.0, 10.0, 13.0], &["minecraft:crafting"]),
    ("minecraft:furnace", [78.0, 32.0, 28.0, 23.0], &["minecraft:smelting", "minecraft:fuel"]),
    ("minecraft:smoker", [78.0, 32.0, 28.0, 23.0], &["minecraft:smoking", "minecraft:fuel"]),
    ("minecraft:blast_furnace", [78.0, 32.0, 28.0, 23.0], &["minecraft:blasting", "minecraft:fuel"]),
    ("minecraft:brewing_stand", [97.0, 16.0, 14.0, 30.0], &["minecraft:brewing"]),
    ("minecraft:anvil", [102.0, 48.0, 22.0, 15.0], &["minecraft:anvil"]),
    ("minecraft:smithing", [68.0, 49.0, 22.0, 15.0], &["minecraft:smithing"]),
];

/// The menu a screen's click areas are keyed by: its menu type, or `inventory` for the player's own inventory (which
/// reports no menu). The creative inventory has none.
fn menu_of<'a>(screen: &ScreenView<'a>) -> Option<&'a str> {
    match screen.menu {
        Some(menu) => Some(menu),
        None if screen.id == "inventory" && screen.mod_screen.is_none() => Some("inventory"),
        None => None,
    }
}

/// The categories of the click area under `at` on `screen`, if any.
pub(crate) fn at(screen: &ScreenView<'_>, at: [f32; 2]) -> Option<&'static [&'static str]> {
    let menu = menu_of(screen)?;
    area_at(menu, [at[0] - screen.rect[0], at[1] - screen.rect[1]])
}

fn area_at(menu: &str, rel: [f32; 2]) -> Option<&'static [&'static str]> {
    AREAS
        .iter()
        .find(|(m, [x, y, w, h], _)| *m == menu && rel[0] >= *x && rel[0] < x + w && rel[1] >= *y && rel[1] < y + h)
        .map(|(_, _, cats)| *cats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_furnace_arrow_shows_smelting_then_fuel_and_its_edges_are_exact() {
        assert_eq!(area_at("minecraft:furnace", [78.0, 32.0]), Some(&["minecraft:smelting", "minecraft:fuel"][..]));
        assert_eq!(area_at("minecraft:furnace", [105.9, 54.9]), Some(&["minecraft:smelting", "minecraft:fuel"][..]));
        assert_eq!(area_at("minecraft:furnace", [106.0, 40.0]), None);
        assert_eq!(area_at("minecraft:crafting", [100.0, 40.0]), Some(&["minecraft:crafting"][..]));
        assert_eq!(area_at("inventory", [140.0, 35.0]), Some(&["minecraft:crafting"][..]));
        assert_eq!(area_at("minecraft:generic_9x3", [100.0, 40.0]), None);
    }
}
