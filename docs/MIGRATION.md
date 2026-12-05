# Moving from Sunrise's built-in JEI to JEI (this mod)

Sunrise builds up to Dev `814d486` shipped a JEI inside the game (`extras/mods/jei`). Sunrise main removed it
(sunrise-org/sunrise#7998), so later builds have no JEI until this mod is installed. It has the same mod id, `jei`.

## Players

1. Install **JEI** from the mod list (Sunrise registry), in each profile that should have it.
2. Your bookmarks come over by themselves. The first time JEI starts in a game folder with no `config/jei/bookmarks.txt`,
   it reads the built-in's `config/jei/bookmarks.json`: item, recipe and fluid bookmarks, in order. Items no longer in
   the game are skipped. From then on JEI keeps them in `bookmarks.txt`. It never changes or deletes `bookmarks.json`,
   so going back to an older build loses nothing.
3. Keys stay the same: R recipes, U uses, A bookmark, Ctrl+O hides the list, and Ctrl+F goes to the search box (all
   rebindable in Options > Controls).
4. What's new against the built-in: an options panel (the button next to the search box) with cheat mode, edit mode
   (click items to hide them), and list and bookmark toggles. There are also pages for where items come from (world
   generation, loot, block and mob drops), drag from the list onto filter slots, and twenty languages.
5. What differs: the list's look and layout follow this mod, not the built-in. See
   [PARITY.md](https://github.com/Joeypc6/JEI-Sunrise/blob/main/PARITY.md) for the full list of differences from Java JEI.

Dev `814d486` and older still have the built-in JEI. Don't install this mod there: the game refuses two mods with the
id `jei`.

## Mod authors

The built-in's Rust plugin API (`JeiPlugin`, `RegisterJeiPluginsEvent`, `RecipeCategory`) is gone with it. This mod
has its own API: `jei::api`, plus `jei::extra_areas` and `jei::ghost`. Declare `jei = { version = "^0.5", optional = true }` and call it inside
`if_installed!(host, jei, ...)`:

| Built-in | This mod |
|---|---|
| `RecipeCategory` (`set_recipe`, `draw`, `tooltip`) | `CategoryDef::new(...)` + `RecipeDef::new().slot(..).fluid(..).text(..)`, or JSON category files in a content mod |
| `register_recipe_catalysts` | `add_catalyst` / `CategoryDef::catalyst` |
| `SubtypeInterpreter` | `register_subtype` |
| `register_extra_ingredients` | `register_extra_stacks` |
| `RecipeTransferHandler` | `register_transfer`, `register_transfer_state`, `register_screen_transfer` |
| `GuiContainerHandler` extra areas | `jei::extra_areas::register_gui_extra_areas`; for every screen `register_global_extra_areas` |
| `jei:information` recipes | `add_info` |
| Opening recipes from code | `api::show_recipes` / `api::show_uses` (also from GuideME) |
| Ghost ingredients (`IGhostIngredientHandler`) | `jei::ghost::register` |

Also new: `register_alias` (Java's `IIngredientAliasRegistration`), and `add_ingredients_at_runtime` /
`remove_ingredients_at_runtime` (Java's `IIngredientManager`), which add stacks to the list or take them out while
playing.
