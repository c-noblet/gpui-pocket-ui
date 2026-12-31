# How to build a Component

Copy `src/material/button.rs` (a control) or `src/material/dialog.rs` with its tests (an overlay).

## Shape

1. One module per Component, kinds of it as a `Variant` enum. No second copy with another name.
2. A `#[derive(IntoElement)]` struct with `impl RenderOnce`. An overlay is a builder with `From<_> for Overlay`.
3. `new(id, label)` takes both. No default id, no unnamed Component. Options are chained.
4. Stateless: the app owns every value and passes it in. An entity is only for text input, drag and timers.
5. Handlers: `on_click(Fn(&ClickEvent, &mut Window, &mut App))` and the like, so that `cx.listener` works.
6. No theme argument. In `render`, `let colors = Theme::colors(window, cx)`.

## Rules

- **Colours**: only fields of `Colors`, with opacity where Material 3 says so. No literal colour. A new pair of text and background, or a new shape on a surface, goes into the contrast test of `src/theme.rs` (4.5:1, 3:1).
- **Shapes**: a corner of a button, field, search bar, card, dialog, menu, sheet, chip or snackbar comes from `Theme::shapes(cx)`, never a literal. The drawn part, its outline and its `state_layer` take that radius; a button's focus ring is `ring_radius(radius)`, concentric, and elsewhere the ring takes the radius itself. FAB, switch, slider, badge, avatar and navigation pills keep their Material shape.
- **Text styles of the app**: a label of a button takes size, line, weight and leading icon side from `Theme::text(cx).button`, never its own constants.
- **Borders of the app**: an overlay container of a family in `Theme::borders` is `relative()` and takes `pressable::border(..)` as its last child.
- **Roles of the app**: the resting outline or line of a field and a quiet icon take the role of `Theme::roles(cx)`.
- **Press**: everything pressable is a `pressable(id, role, label, disabled, colors.primary, on_click)`. Never `on_mouse_down` for an action.
- **Gesture-only actions**: an action behind a gesture is also offered to a screen reader, and has a key. Where `a11y::actions_on_node()` (Android), `a11y::declare` puts a long press and custom actions on the element's own node; it uses the element's `a11y_synthetic_children`, so not on a flagged (disabled) element. Elsewhere (`accesskit_ios` 0.1.2 passes neither) `a11y::spoken_action(id, label, run)` draws a node of its own that touches go through. A Component that shows a row takes a `ListTile` by a `tile` constructor, so that the actions of the row are on the node the screen reader stops on.
- **Hiding a built-in control**: an option that takes away a button (`SwipeRow::hide_actions_button`, `ReorderList::hide_move_buttons`) keeps its action reachable by a screen reader, or says in its doc that the app must offer it, and hides from screen readers what no longer does anything.
- **State**: `aria_toggled` or `aria_selected` on the pressable. What gpui cannot say (expanded) goes in the label: "Settings, collapsed".
- **Pressed**: the drawn part is `relative()` and takes `state_layer(content)` as its first child, unless disabled.
- **Disabled**: `pressable` handles focus and the tree; draw fill `on_surface` at 0.12 and content at 0.38.
- **Text**: size and line height in `rems` (pixels of the Material type scale / 16). No fixed width or height around text: use `min_w`, `min_h`, `max_w`, let it wrap (`min_w_0` on the flex child).
- **Target**: at least `TARGET` (48 dp) each way. What is drawn may be smaller inside it: a text field lower than 48 keeps its pointer handlers on a wrapper of 48.
- **Background**: a box the app may fill takes `fill(fn(&Colors) -> Hsla)`, never a colour, and keeps its own look without it. A row in a card is the case to watch: gpui clips to rectangles, so a row paints `fill` only while it moves and is transparent at rest, `fill` being the colour of what it is on.
- **Content colour**: `Button::content(fn(&Colors) -> Hsla)` for the label, icon and press layer, like `fill`; `disabled`, `destructive` and a toggle that is on come first.
- **Destructive**: an action that cannot be undone is an option `destructive()`, drawn in the error roles, never a colour of the app's.
- **Sizes**: `height(dp)` and `full_width()` change what is drawn, never the target below 48 dp. `Card::padding` and `Card::gap` may go to 0.
- **Read**: gpui gives no accessibility node to a plain `div().child(text)`. Text of the app's that a Component draws is in the label of its own node, or in a node of its own (`a11y::text`), never both. A pressable's name holds all the text in it.
- **Text in a child the app gives** (`Dialog::child`, `Card::child`, a sheet's content) is the app's to expose: `div().id("note").role(Role::Label).aria_label(text.clone()).child(text)`, with an id unique among its siblings.
- **Strings**: the Component writes none. Labels, also of icons, come from the app.
- **Icons**: `Icon::new(path, label)` when it is the whole content, a bare path next to text. SVG only, no emoji, no glyph such as "✓". A new shipped icon is a Material Symbol added to `src/icon.rs`.
- **Overlay** (dialog, sheet, drawer, menu, search view): the app holds an `OverlayState`; the Component becomes an `Overlay` with a label, a role, a `Placement` and an `on_dismiss`. Never draw your own scrim or bind Back.
- **Room**: an overlay with actions keeps them on screen and scrolls what is above; the text field typed in there is followed with `answer_autoscroll`. `Overlay::room` tells a Component what the safe area and the keyboard leave, for a low window.
- **Dialog actions**: `Theme::dialog_action_padding` narrows them; unset, each keeps the padding of its variant.
- **Large text**: the bar of a full window keeps its title on one line, cut after a whole word, and puts an action that does not fit beside it under the row (`full_screen_dialog.rs`).
- **Back** is the key `back`.
- **Numbers** from Material 3 are named constants, with the specification's page linked in the module doc.
- **Code**: every public item has `///`. Functions within 60 lines. Remove the old API and update the gallery in the same commit. A file with a modification notice keeps it.

## Host tests

`src/test_support.rs`: `open`, `tap`, `touch_tap`, `swipe`, `press`, `tree`, `Count`. Controls are found by id (`cx.debug_bounds("id")`). `simulate_keystrokes` never clicks: use `press`.

Every pressable Component has:

1. Clicks on mouse or finger release, not on press.
2. A swipe that starts on it scrolls and does not click.
3. Every target is at least 48 dp.
4. `tab` reaches it, `enter` and `space` click; a disabled one is skipped.
5. `tree`: role, label, toggled or selected; a disabled one has no `Click`.
6. A long label in a 240 dp box stays inside it and grows at `set_rem_size(px(32.0))`.

A Component with text and no action has 6 and `tree`. An overlay has:

1. `back` and `escape` close it.
2. The focus goes in and comes back.
3. `tab` and `shift-tab` stay inside.
4. The page behind takes no touch and is hidden (`a11y::probe`).
5. The scrim closes it when allowed, and only then.
6. It keeps clear of the safe area and the keyboard.
7. At 200 % text in a 320 dp window it stays inside.

## Ready

A Component is Ready, and only then labelled so in the README, when:

- it follows every rule above and its host tests pass;
- the gallery shows each variant and each state, driven by labels;
- on a phone, in the gallery: touch, scrolling over it, a keyboard (tab, enter, Back), TalkBack (name, role, state, activation), light and dark, system font size at its largest.
