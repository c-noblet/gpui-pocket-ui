# gpui-pocket-ui

Components for [GPUI](https://github.com/zed-industries/zed) apps on a phone, built on
[`gpui-pocket`](https://github.com/c-noblet/gpui-pocket). I build it for my own apps.

A Component is a Draft until it can be used by touch, by keyboard and with a screen reader,
and was proven in the gallery on a real phone. None has been, so every one is a Draft. Expect
missing roles and labels, fixed colours and API changes.

| Component | Module | Label |
|---|---|---|
| Buttons: elevated, filled, tonal, outlined, text, icon | `material` | Draft |
| FAB, extended FAB | `material` | Draft |
| Chip | `material` | Draft |
| Segmented button | `material` | Draft |
| Checkbox, radio | `material` | Draft |
| Switch | `material` | Draft |
| Slider, range slider, with tick marks and a value label | `material` | Draft |
| Text field | `material` | Draft |
| Search bar (a kind of text field), search view | `material` | Draft |
| Menu, with section headers and submenus | `material` | Draft |
| Markdown | `material` | Draft |
| Ruby (readings above text, also in Markdown) | `material` | Draft |
| Formulas in Markdown (feature `math`, off by default) | `material` | Draft |
| Mermaid diagrams in Markdown (feature `mermaid`, off by default) | `material` | Draft |
| Top app bar, bottom app bar | `material` | Draft |
| Navigation bar, rail, drawer | `material` | Draft |
| Tab bar | `material` | Draft |
| List tile, expansion tile | `material` | Draft |
| Card | `material` | Draft |
| Banner (a card with text buttons) | `material` | Draft |
| Long list with pull to refresh | `material` | Draft |
| Row with swipe actions | `material` | Draft |
| Reorderable list | `material` | Draft |
| Data table | `material` | Draft |
| Empty and error state | `material` | Draft |
| Image with loading and error states | `material` | Draft |
| Carousel | `material` | Draft |
| Pager with dots | `material` | Draft |
| Divider, tooltip, badge, avatar, skeleton, stat card | `material` | Draft |
| Scaffold | `material` | Draft |
| Dialogs: basic, full screen, simple | `material` | Draft |
| Bottom sheet (also partly open), snackbar (spoken on Android) | `material` | Draft |
| Progress indicators: linear, circular | `material` | Draft |
| Panel, buttons, segmented control, settings list, toggle | `glass` | Draft |
| Notification banner, search bar, slider, tab bar, hero card | `glass` | Draft |
| Select | `material` | Draft |
| Autocomplete | `material` | Draft |
| Number stepper | `material` | Draft |
| Date picker | `material` | Draft |
| Time input (no dial) | `material` | Draft |
| Code entry | `material` | Draft |
| Rating | `material` | Draft |
| Stepper for a flow in steps | `material` | Draft |
| Button group, split button (the connected group is the segmented button) | `material` | Draft |
| FAB menu | `material` | Draft |
| Toolbar: floating, vertical, docked | `material` | Draft |

## Use

```toml
gpui-pocket-ui = { git = "https://github.com/c-noblet/gpui-pocket-ui", branch = "main" }
```

The crate is not on crates.io. It needs `gpui` 0.3.0.

Features, all off by default:

| Feature | Adds |
|---|---|
| `word-dictionaries` | Words inside Japanese, Chinese, Thai, Khmer, Lao and Burmese, and line ends inside the last four; 3.06 MB in an arm64 release |
| `math` | `$formulas$` in Markdown |
| `mermaid` | Mermaid blocks in Markdown |

Without `word-dictionaries`:

- a double tap, a long press or ctrl+arrow in a text field, and a long press in Markdown,
  take a whole Japanese or Chinese sentence up to its punctuation, or a whole Thai run up to
  a space. Katakana, Latin letters and digits are still cut apart in Japanese;
- Japanese and Chinese lines still break between characters;
- a Thai, Khmer, Lao or Burmese line breaks at spaces only, and between characters when one
  run is wider than the page.

At startup, give the theme (`Theme::default()` is the Material 3 baseline) and the icons,
next to the app's own assets:

```rust,ignore
Application::with_platform(platform)
    .with_assets(gpui_pocket_ui::icon::Assets::new(MyAssets)) // or Assets::new(())
    .run(|cx| {
        gpui_pocket_ui::init(gpui_pocket_ui::theme::Theme::default(), cx);
        // open the window
    });
```

The theme also holds the corner radii, in dp, of each family of Components: `button`,
`icon_button`, `field`, `search_bar`, `card`, `dialog`, `menu`, `sheet`, `chip` and
`snackbar`. The default is the Material 3 rendering; `Shapes::FULL` is a pill and 0 is a
square corner.

```rust,ignore
let mut theme = Theme::default();
theme.shapes.button = 12.0;
theme.shapes.icon_button = 12.0;
gpui_pocket_ui::init(theme, cx);
```

The FAB, the switch, the slider, the badge, the avatar and the navigation pills keep their
Material shape.

`Theme::text.button` is the label of the buttons: size (14), line (20), weight (medium) and
the side of a leading icon (18), in dp at 100 % text; size and line follow the text size.
`Button`, `SplitButton`, `SegmentedButton`, the extended FAB (which keeps its 24 dp icon),
the snackbar action and the dialog actions follow it. A button grows taller only when the
label does not fit its height.

`Theme::text.dialog_title` is the title of `Dialog` and `SimpleDialog`: size (24), line
(32) and weight (normal). `FullScreenDialog` keeps the title of its top bar, and a rich
tooltip its subhead.

`Theme::borders` draws a line of 1 dp around a family: `menu` (`Menu` and the list of an
`Autocomplete`) and `dialog` (`Dialog` and `SimpleDialog`), each the colour role to use,
none by default. It follows the radius, moves nothing and stays over the press layer of
the rows. It helps where the menu and what is under it have the same colour.

```rust,ignore
theme.borders.menu = Some(|colors| colors.outline_variant);
```

`Theme::roles` names the roles of `field_outline` (a resting outlined `TextField`,
`Select` and `CodeInput`; `outline`), `field_line` (the line of a resting filled field; `on
surface variant`) and `icon` (`on surface variant`). The icon role is that of text and
outlined icon buttons (so those of a top app bar, of a field's trailing button and of a
`NumberStepper`), of the leading icon of a text field, of the arrow of a `Select`, and of
the icons of list tiles, expansion tiles and menu items. Focus, error, disabled, selected
and destructive colours do not change, and neither do the icons of the search bar,
navigation bar, rail and drawer, tabs, chips, simple dialog and search view. The defaults
reach 3:1 against the baseline surfaces; an app that names others keeps that contrast
itself, light and dark.

```rust,ignore
theme.roles.field_outline = |colors| colors.on_surface_variant;
theme.roles.icon = |colors| colors.primary;
```

End a literal of `Theme`, and of the structs inside it, with `..Default::default()`: a later
version may add a field.

```rust,ignore
let theme = Theme {
    text: Texts {
        button: ButtonText {
            size: 16.0,
            line: 24.0,
            weight: FontWeight::SEMIBOLD,
            ..Default::default()
        },
        ..Default::default()
    },
    ..Default::default()
};
```

A `MenuItem` takes `destructive()` too. `content(|colors| ..)` sets the colour of a button's
label and icon, and of its press; a disabled button, a destructive one and a toggle that is
on keep theirs. A `Button` can be `destructive()` (the error colours), `full_width()`, taller or lower with
`height(dp)`, and `fill(|colors| ..)` gives an outlined one a background role.
`on_long_press(label, handler)` adds a second action to a hold. On Android it is the long
press of the button's node, read by TalkBack as "double-tap and hold to " and the label, so
name it by what it does; on iOS a screen reader finds a second button named `label`. A
keyboard runs it with shift+enter or the `menu` key.

```rust,ignore
Button::new("play", "Play")
    .on_click(cx.listener(Self::play))
    .on_long_press("Play from the start", cx.listener(Self::restart));
```

The placeholder of a field of one line, of a secret and of the search bar stays on one
line and ends with "…" when it does not fit; a multi-line field wraps it. Screen readers
get the whole of it. The supporting and error lines always wrap.

Enter in a field of one line sends `TextFieldEvent::Submitted` and closes the keyboard.
`keep_keyboard_on_submit()` keeps the keyboard and the focus, for a list filled one item
after the other.

`autocapitalize(Autocapitalize::Sentences)` (or `Words`, `Characters`) has the soft keyboard
start with a capital, from the field's text and caret. The default is `None`. Secrets and
fields with another keyboard (email, address, number) never get capitals.

`set_label`, `set_placeholder` and `set_labels` (the buttons over a selection) change the
texts of a field that is in use, for a language change while the app runs.

A `TextField` and a `Select` take `fill(|colors| ..)` (a background role, for an outlined field
on a grey page), `hide_label()` (the label still names them to screen readers) and
`height(dp)` (56 by default, 40 at least, with a touch area of 48 dp). `CodeInput` takes
`fill`. A field beside a `Button` of the same height lines up with it in a row with
`items_center`.

```rust,ignore
TextField::new("amount", "Amount", cx)
    .variant(Variant::Outlined)
    .fill(|colors| colors.surface_container_lowest)
    .hide_label()
    .height(48.0);
```

A box that imposes a background takes `fill(|colors| ..)` to name another role: `Card`,
`SwipeRow`, `ReorderList`, `TabBar`, `TopAppBar` (at rest; scrolled, it stays
`surface container`), `Scaffold`, `NavigationRail`, `NavigationDrawer`, `FullScreenDialog`
and `Avatar` (the edge that cuts it out). `fill` takes a role, so it follows light and dark.

gpui clips to rectangles, so a row that is painted covers the rounded corners of the card
that holds it. With `fill`, a `SwipeRow` or `ReorderList` is transparent at rest and painted
only while it moves: give it the role of what it is on. White rows in a white card:

```rust,ignore
fn white(colors: &Colors) -> Hsla {
    colors.surface_container_lowest
}

Card::new("mail", "Mail").fill(white).child(
    SwipeRow::new("lunch", "Actions for Lunch", tile).end_action(delete).fill(white),
);
```

`Card` takes `padding(dp)` (16 by default) and `gap(dp)` between its parts (8 by default);
with both at 0, rows fill the card and touch. `SwipeRow::hide_actions_button()` removes the
button at the end of the row, and the app has to offer the actions elsewhere to keyboard and
touch users. `ReorderList::hide_move_buttons()` is for rows with their own up and down
buttons: the handle only drags and takes the arrow keys, and screen readers do not find it.

A screen reader still finds the actions of a row without its button. Make the row with the
tile it shows, and on Android they are custom actions of that tile, in TalkBack's actions
menu; so are "move up" and "move down" for a list without its buttons:

```rust,ignore
SwipeRow::tile("lunch", "Actions for Lunch", ListTile::new("tile", "Lunch"))
    .end_action(delete)
    .hide_actions_button();
ReorderItem::tile("milk", "Reorder Milk", ListTile::new("tile-milk", "Milk"));
```

A row made with `new`, a disabled tile, and every row on iOS give each swipe action a button
of its own that only a screen reader finds; `ReorderItem::new` gives no moves. A tile also
takes actions of its own with `ListTile::action(label, handler)`.

A long headline of a `ListTile` or an `ExpansionTile` wraps; `single_line()` keeps it on one
line that ends in "…". A screen reader still says all of it.

A snackbar whose message, action and close button do not fit on one line gives the message
the full width and puts the two buttons under it.

Put an `OverlayHost` at the root of the window for dialogs:
`OverlayHost::new(page).overlay(Dialog::new(&self.dialog, "Title", cx.listener(Self::keep)))`.

`Theme::dialog_action_padding` is the padding beside the label of the two actions of a
`Dialog`, in dp. It is unset by default, which keeps 12 for a text button and 24 for the
others; a lower value keeps two long labels on one row of a narrow phone.

```rust,ignore
theme.dialog_action_padding = Some(12.0);
```

The title of a `FullScreenDialog` stays on one line and is cut after a whole word; an action
that does not fit beside it goes under it, over the whole width.

A `Dialog` also takes `destructive()`, `confirm_variant(..)`, `dismiss_variant(..)` and
`child(..)` for a Component under the text. Its actions stay on screen while the rest
scrolls, also with the keyboard up on a phone held sideways.

```rust,ignore
Dialog::new(&self.rename, "Rename", cx.listener(Self::keep))
    .child(self.name.clone())
    .dismiss("Cancel", cx.listener(Self::cancel))
    .confirm("Rename", cx.listener(Self::rename))
    .confirm_variant(Variant::Filled);
```

`OverlayHost` applies Android's font size setting: it multiplies the window's rem, one set
with `window.set_rem_size` included, by `gpui_pocket::font_scale()`. An app that handles the
setting itself calls `ignore_system_font_scale()`. The activity needs `fontScale` in its
`configChanges`. Text sized in pixels does not follow, and iOS has no such scale.

On iOS `gpui-pocket` gives `gpui` no insets, so overlays do not avoid the safe area or the
keyboard there.

How a Component is built: `docs/component-model.md`.

## Gallery links

On Android, `pocketui://<page>` opens a page of the gallery directly:

```sh
adb shell am start -S -a android.intent.action.VIEW -d pocketui://buttons \
  io.github.c_noblet.gpui_pocket_ui.gallery/io.github.c_noblet.gpui_pocket.GpuiActivity
```

The pages are `buttons`, `chips`, `selection`, `menus`, `navigation`, `lists`, `dialogs`,
`feedback`, `long-list`, `rows`, `content`, `shared`, `glass`, `form`, `drawer`, `tooltips`, `markdown`, `readings`, `formulas`, `diagrams`, `select`, `autocomplete`, `number-stepper`, `date`, `time`, `code`, `rating`, `steps`, `button-groups`, `fab-menu` and `toolbar`.

## Gallery

`gallery/` is an app that shows the Components. With the Android SDK, the NDK and `cargo-ndk`:

```sh
cd gallery
./build.sh android --device
```

iOS is compiled by a CI workflow started by hand, and was not tried on a device.

## Licence

Apache-2.0. See `NOTICE` for where the code comes from.
