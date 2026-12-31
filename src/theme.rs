//! The colours and shapes of the app, given once as a gpui global.

use gpui::{App, FontWeight, Global, Hsla, Window, WindowAppearance, rgb};

/// Every Material 3 colour role, for one appearance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colors {
    /// The `primary` role.
    pub primary: Hsla,
    /// The `on primary` role.
    pub on_primary: Hsla,
    /// The `primary container` role.
    pub primary_container: Hsla,
    /// The `on primary container` role.
    pub on_primary_container: Hsla,
    /// The `inverse primary` role.
    pub inverse_primary: Hsla,
    /// The `primary fixed` role.
    pub primary_fixed: Hsla,
    /// The `primary fixed dim` role.
    pub primary_fixed_dim: Hsla,
    /// The `on primary fixed` role.
    pub on_primary_fixed: Hsla,
    /// The `on primary fixed variant` role.
    pub on_primary_fixed_variant: Hsla,
    /// The `secondary` role.
    pub secondary: Hsla,
    /// The `on secondary` role.
    pub on_secondary: Hsla,
    /// The `secondary container` role.
    pub secondary_container: Hsla,
    /// The `on secondary container` role.
    pub on_secondary_container: Hsla,
    /// The `secondary fixed` role.
    pub secondary_fixed: Hsla,
    /// The `secondary fixed dim` role.
    pub secondary_fixed_dim: Hsla,
    /// The `on secondary fixed` role.
    pub on_secondary_fixed: Hsla,
    /// The `on secondary fixed variant` role.
    pub on_secondary_fixed_variant: Hsla,
    /// The `tertiary` role.
    pub tertiary: Hsla,
    /// The `on tertiary` role.
    pub on_tertiary: Hsla,
    /// The `tertiary container` role.
    pub tertiary_container: Hsla,
    /// The `on tertiary container` role.
    pub on_tertiary_container: Hsla,
    /// The `tertiary fixed` role.
    pub tertiary_fixed: Hsla,
    /// The `tertiary fixed dim` role.
    pub tertiary_fixed_dim: Hsla,
    /// The `on tertiary fixed` role.
    pub on_tertiary_fixed: Hsla,
    /// The `on tertiary fixed variant` role.
    pub on_tertiary_fixed_variant: Hsla,
    /// The `error` role.
    pub error: Hsla,
    /// The `on error` role.
    pub on_error: Hsla,
    /// The `error container` role.
    pub error_container: Hsla,
    /// The `on error container` role.
    pub on_error_container: Hsla,
    /// The `surface` role.
    pub surface: Hsla,
    /// The `surface dim` role.
    pub surface_dim: Hsla,
    /// The `surface bright` role.
    pub surface_bright: Hsla,
    /// The `surface container lowest` role.
    pub surface_container_lowest: Hsla,
    /// The `surface container low` role.
    pub surface_container_low: Hsla,
    /// The `surface container` role.
    pub surface_container: Hsla,
    /// The `surface container high` role.
    pub surface_container_high: Hsla,
    /// The `surface container highest` role.
    pub surface_container_highest: Hsla,
    /// The `on surface` role.
    pub on_surface: Hsla,
    /// The `on surface variant` role.
    pub on_surface_variant: Hsla,
    /// The `outline` role.
    pub outline: Hsla,
    /// The `outline variant` role.
    pub outline_variant: Hsla,
    /// The `inverse surface` role.
    pub inverse_surface: Hsla,
    /// The `inverse on surface` role.
    pub inverse_on_surface: Hsla,
    /// The `scrim` role.
    pub scrim: Hsla,
    /// The `shadow` role.
    pub shadow: Hsla,
}

impl Colors {
    /// The Material 3 baseline light scheme.
    pub fn light() -> Self {
        Self {
            primary: rgb(0x6750A4).into(),
            on_primary: rgb(0xFFFFFF).into(),
            primary_container: rgb(0xEADDFF).into(),
            on_primary_container: rgb(0x4F378B).into(),
            inverse_primary: rgb(0xD0BCFF).into(),
            primary_fixed: rgb(0xEADDFF).into(),
            primary_fixed_dim: rgb(0xD0BCFF).into(),
            on_primary_fixed: rgb(0x21005D).into(),
            on_primary_fixed_variant: rgb(0x4F378B).into(),
            secondary: rgb(0x625B71).into(),
            on_secondary: rgb(0xFFFFFF).into(),
            secondary_container: rgb(0xE8DEF8).into(),
            on_secondary_container: rgb(0x4A4458).into(),
            secondary_fixed: rgb(0xE8DEF8).into(),
            secondary_fixed_dim: rgb(0xCCC2DC).into(),
            on_secondary_fixed: rgb(0x1D192B).into(),
            on_secondary_fixed_variant: rgb(0x4A4458).into(),
            tertiary: rgb(0x7D5260).into(),
            on_tertiary: rgb(0xFFFFFF).into(),
            tertiary_container: rgb(0xFFD8E4).into(),
            on_tertiary_container: rgb(0x633B48).into(),
            tertiary_fixed: rgb(0xFFD8E4).into(),
            tertiary_fixed_dim: rgb(0xEFB8C8).into(),
            on_tertiary_fixed: rgb(0x31111D).into(),
            on_tertiary_fixed_variant: rgb(0x633B48).into(),
            error: rgb(0xB3261E).into(),
            on_error: rgb(0xFFFFFF).into(),
            error_container: rgb(0xF9DEDC).into(),
            on_error_container: rgb(0x8C1D18).into(),
            surface: rgb(0xFEF7FF).into(),
            surface_dim: rgb(0xDED8E1).into(),
            surface_bright: rgb(0xFEF7FF).into(),
            surface_container_lowest: rgb(0xFFFFFF).into(),
            surface_container_low: rgb(0xF7F2FA).into(),
            surface_container: rgb(0xF3EDF7).into(),
            surface_container_high: rgb(0xECE6F0).into(),
            surface_container_highest: rgb(0xE6E0E9).into(),
            on_surface: rgb(0x1D1B20).into(),
            on_surface_variant: rgb(0x49454F).into(),
            outline: rgb(0x79747E).into(),
            outline_variant: rgb(0xCAC4D0).into(),
            inverse_surface: rgb(0x322F35).into(),
            inverse_on_surface: rgb(0xF5EFF7).into(),
            scrim: rgb(0x000000).into(),
            shadow: rgb(0x000000).into(),
        }
    }

    /// The Material 3 baseline dark scheme.
    pub fn dark() -> Self {
        Self {
            primary: rgb(0xD0BCFF).into(),
            on_primary: rgb(0x381E72).into(),
            primary_container: rgb(0x4F378B).into(),
            on_primary_container: rgb(0xEADDFF).into(),
            inverse_primary: rgb(0x6750A4).into(),
            primary_fixed: rgb(0xEADDFF).into(),
            primary_fixed_dim: rgb(0xD0BCFF).into(),
            on_primary_fixed: rgb(0x21005D).into(),
            on_primary_fixed_variant: rgb(0x4F378B).into(),
            secondary: rgb(0xCCC2DC).into(),
            on_secondary: rgb(0x332D41).into(),
            secondary_container: rgb(0x4A4458).into(),
            on_secondary_container: rgb(0xE8DEF8).into(),
            secondary_fixed: rgb(0xE8DEF8).into(),
            secondary_fixed_dim: rgb(0xCCC2DC).into(),
            on_secondary_fixed: rgb(0x1D192B).into(),
            on_secondary_fixed_variant: rgb(0x4A4458).into(),
            tertiary: rgb(0xEFB8C8).into(),
            on_tertiary: rgb(0x492532).into(),
            tertiary_container: rgb(0x633B48).into(),
            on_tertiary_container: rgb(0xFFD8E4).into(),
            tertiary_fixed: rgb(0xFFD8E4).into(),
            tertiary_fixed_dim: rgb(0xEFB8C8).into(),
            on_tertiary_fixed: rgb(0x31111D).into(),
            on_tertiary_fixed_variant: rgb(0x633B48).into(),
            error: rgb(0xF2B8B5).into(),
            on_error: rgb(0x601410).into(),
            error_container: rgb(0x8C1D18).into(),
            on_error_container: rgb(0xF9DEDC).into(),
            surface: rgb(0x141218).into(),
            surface_dim: rgb(0x141218).into(),
            surface_bright: rgb(0x3B383E).into(),
            surface_container_lowest: rgb(0x0F0D13).into(),
            surface_container_low: rgb(0x1D1B20).into(),
            surface_container: rgb(0x211F26).into(),
            surface_container_high: rgb(0x2B2930).into(),
            surface_container_highest: rgb(0x36343B).into(),
            on_surface: rgb(0xE6E0E9).into(),
            on_surface_variant: rgb(0xCAC4D0).into(),
            outline: rgb(0x938F99).into(),
            outline_variant: rgb(0x49454F).into(),
            inverse_surface: rgb(0xE6E0E9).into(),
            inverse_on_surface: rgb(0x322F35).into(),
            scrim: rgb(0x000000).into(),
            shadow: rgb(0x000000).into(),
        }
    }
}

/// The corner radius, in dp, of what each family of Components draws.
///
/// The default is the Material 3 rendering. 0 gives square corners, and [`Shapes::FULL`]
/// a pill or a circle. A negative value or NaN counts as 0. The FAB, the switch, the
/// slider, the badge, the avatar and the navigation pills keep their Material shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shapes {
    /// A [`Button`](crate::material::Button) with a label, and the outer corners of a
    /// split button and of a segmented button (20 at most for those two).
    pub button: f32,
    /// An icon button.
    pub icon_button: f32,
    /// A text field (the top of a filled one), a select and a code input.
    pub field: f32,
    /// The search variant of a text field.
    pub search_bar: f32,
    /// A card.
    pub card: f32,
    /// A dialog.
    pub dialog: f32,
    /// A menu and the list of an autocomplete.
    pub menu: f32,
    /// The top of a bottom sheet.
    pub sheet: f32,
    /// A chip.
    pub chip: f32,
    /// A snackbar.
    pub snackbar: f32,
}

impl Shapes {
    /// Corners as round as the size allows.
    pub const FULL: f32 = 9999.0;

    /// Without the values no corner can have.
    fn cleaned(self) -> Self {
        // `max` also turns NaN into 0.
        let clean = |radius: f32| radius.max(0.0);
        Self {
            button: clean(self.button),
            icon_button: clean(self.icon_button),
            field: clean(self.field),
            search_bar: clean(self.search_bar),
            card: clean(self.card),
            dialog: clean(self.dialog),
            menu: clean(self.menu),
            sheet: clean(self.sheet),
            chip: clean(self.chip),
            snackbar: clean(self.snackbar),
        }
    }
}

impl Default for Shapes {
    fn default() -> Self {
        Self {
            button: Self::FULL,
            icon_button: Self::FULL,
            field: 4.0,
            search_bar: Self::FULL,
            card: 12.0,
            dialog: 28.0,
            menu: 4.0,
            sheet: 28.0,
            chip: 8.0,
            snackbar: 4.0,
        }
    }
}

/// The label of the buttons: [`Button`](crate::material::Button), split, segmented and
/// extended floating action buttons, and the actions of a snackbar and a dialog.
///
/// Lengths are in dp at 100 % text; the size and the line follow the text size. A negative
/// value or NaN counts as 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonText {
    /// The font size, 14 by default.
    pub size: f32,
    /// The line height, 20 by default.
    pub line: f32,
    /// The weight, medium by default.
    pub weight: FontWeight,
    /// The side of a leading icon, 18 by default. It does not follow the text size. An
    /// extended floating action button keeps its 24 dp icon.
    pub icon: f32,
}

/// The line of a Material button label.
const BUTTON_LINE: f32 = 20.0;
/// The most room above and below the label of a button.
const BUTTON_PADDING_Y: f32 = 8.0;
/// Dp in one rem at 100 % text.
const REM: f32 = 16.0;

impl ButtonText {
    /// Without the values no text can have.
    pub(crate) fn cleaned(self) -> Self {
        // `max` also turns NaN into 0.
        let clean = |length: f32| length.max(0.0);
        Self {
            size: clean(self.size),
            line: clean(self.line),
            icon: clean(self.icon),
            ..self
        }
    }

    pub(crate) fn size(&self) -> f32 {
        self.size / REM
    }

    pub(crate) fn line(&self) -> f32 {
        self.line / REM
    }

    /// The room above and below the label of a button `height` high whose outline takes
    /// `border` of it, both sides together.
    pub(crate) fn padding_y(&self, height: f32, border: f32) -> f32 {
        // A Material label leaves the outline out, as these buttons always have.
        let border = if self.line > BUTTON_LINE { border } else { 0.0 };
        ((height - self.line - border) / 2.0).clamp(0.0, BUTTON_PADDING_Y)
    }
}

impl Default for ButtonText {
    fn default() -> Self {
        Self {
            size: 14.0,
            line: BUTTON_LINE,
            weight: FontWeight::MEDIUM,
            icon: 18.0,
        }
    }
}

/// The title of a [`Dialog`](crate::material::Dialog) and of a
/// [`SimpleDialog`](crate::material::SimpleDialog). The title of a full screen dialog is
/// that of a top bar, and the one of a rich tooltip a subhead: neither follows it.
///
/// Lengths are as in [`ButtonText`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DialogTitle {
    /// The font size, 24 by default.
    pub size: f32,
    /// The line height, 32 by default.
    pub line: f32,
    /// The weight, normal by default.
    pub weight: FontWeight,
}

impl DialogTitle {
    pub(crate) fn size(&self) -> f32 {
        self.size / REM
    }

    pub(crate) fn line(&self) -> f32 {
        self.line / REM
    }
}

impl Default for DialogTitle {
    fn default() -> Self {
        Self {
            size: 24.0,
            line: 32.0,
            weight: FontWeight::NORMAL,
        }
    }
}

/// The text styles an app may change.
///
/// Name the fields you set and end a literal with `..Default::default()`: more may come.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Texts {
    /// The label of the buttons.
    pub button: ButtonText,
    /// The title of a dialog.
    pub dialog_title: DialogTitle,
}

impl Texts {
    /// Without the values no text can have.
    fn cleaned(self) -> Self {
        // `max` also turns NaN into 0.
        let clean = |length: f32| length.max(0.0);
        let title = self.dialog_title;
        Self {
            button: self.button.cleaned(),
            dialog_title: DialogTitle {
                size: clean(title.size),
                line: clean(title.line),
                ..title
            },
        }
    }
}

/// The line of 1 dp around the menus and the dialogs, as the colour role it is drawn
/// with. None by default. It follows the family's radius of [`Shapes`] and takes no room.
///
/// Name the fields you set and end a literal with `..Default::default()`: more may come.
#[derive(Debug, Clone, Copy, Default)]
pub struct Borders {
    /// A [`Menu`](crate::material::Menu) and the list of an
    /// [`Autocomplete`](crate::material::Autocomplete).
    pub menu: Option<fn(&Colors) -> Hsla>,
    /// A [`Dialog`](crate::material::Dialog) and a
    /// [`SimpleDialog`](crate::material::SimpleDialog).
    pub dialog: Option<fn(&Colors) -> Hsla>,
}

/// The colour roles of the outlines of fields and of the icons.
///
/// The default roles reach 3:1 against every surface of the baseline schemes. An app that
/// names others answers for that contrast, in both schemes.
///
/// Name the fields you set and end a literal with `..Default::default()`: more may come.
#[derive(Debug, Clone, Copy)]
pub struct Roles {
    /// The outline of an outlined [`TextField`](crate::material::TextField) at rest, of a
    /// [`Select`](crate::material::Select) and of a
    /// [`CodeInput`](crate::material::CodeInput); `outline` by default.
    pub field_outline: fn(&Colors) -> Hsla,
    /// The line under a filled text field at rest; `on surface variant` by default.
    pub field_line: fn(&Colors) -> Hsla,
    /// The icons of text and outlined icon buttons (those of a top app bar are such), the
    /// leading icon of a text field, the arrow of a select, the icons of a list tile and of
    /// a menu item; `on surface variant` by default.
    pub icon: fn(&Colors) -> Hsla,
}

impl Default for Roles {
    fn default() -> Self {
        Self {
            field_outline: |colors| colors.outline,
            field_line: |colors| colors.on_surface_variant,
            icon: |colors| colors.on_surface_variant,
        }
    }
}

/// Which of the two schemes is shown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Appearance {
    /// What the system says.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

/// The colours, shapes, borders, roles and text styles of the app. Give it to [`crate::init`]; the default is the baseline.
///
/// Change it later with `cx.set_global`, then `cx.refresh_windows()`. End a literal of it,
/// and of the structs inside, with `..Default::default()`, so that a new field does not
/// break the app.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    /// Used when the appearance is light.
    pub light: Colors,
    /// Used when the appearance is dark.
    pub dark: Colors,
    /// Which scheme is shown.
    pub appearance: Appearance,
    /// The corner radii of the Components.
    pub shapes: Shapes,
    /// The text styles of the Components.
    pub text: Texts,
    /// The borders of the menus and the dialogs.
    pub borders: Borders,
    /// The roles of the field outlines and of the icons.
    pub roles: Roles,
    /// The padding beside the label of the two actions of a `Dialog`, in dp. None, the
    /// default, keeps that of their variant: 12 for a text button, 24 for the others.
    pub dialog_action_padding: Option<f32>,
}

impl Global for Theme {}

/// Two themes are equal when they draw the same. Their roles are compared by the colours
/// they give, since one function can have several addresses in a release build.
impl PartialEq for Theme {
    fn eq(&self, other: &Self) -> bool {
        self.light == other.light
            && self.dark == other.dark
            && self.appearance == other.appearance
            && self.shapes == other.shapes
            && self.text == other.text
            && self.dialog_action_padding == other.dialog_action_padding
            && self.role_colors() == other.role_colors()
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            light: Colors::light(),
            dark: Colors::dark(),
            appearance: Appearance::System,
            shapes: Shapes::default(),
            text: Texts::default(),
            borders: Borders::default(),
            roles: Roles::default(),
            dialog_action_padding: None,
        }
    }
}

impl Theme {
    /// The theme of the app, or the baseline when it gave none.
    pub fn get(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    /// What the borders and roles give, in the light and the dark scheme.
    fn role_colors(&self) -> [[Option<Hsla>; 5]; 2] {
        let roles = [
            self.borders.menu,
            self.borders.dialog,
            Some(self.roles.field_outline),
            Some(self.roles.field_line),
            Some(self.roles.icon),
        ];
        [self.light, self.dark].map(|colors| roles.map(|role| role.map(|role| role(&colors))))
    }

    /// The corner radii a Component draws with.
    pub fn shapes(cx: &App) -> Shapes {
        Self::get(cx).shapes.cleaned()
    }

    /// The text styles a Component draws with.
    pub fn text(cx: &App) -> Texts {
        Self::get(cx).text.cleaned()
    }

    /// The roles a Component draws outlines and icons with.
    pub fn roles(cx: &App) -> Roles {
        Self::get(cx).roles
    }

    /// Whether this window shows the dark scheme.
    pub fn is_dark(&self, window: &Window) -> bool {
        match self.appearance {
            Appearance::Light => false,
            Appearance::Dark => true,
            Appearance::System => match window.appearance() {
                WindowAppearance::Dark | WindowAppearance::VibrantDark => true,
                WindowAppearance::Light | WindowAppearance::VibrantLight => false,
            },
        }
    }

    /// The colours a Component draws with, in this window.
    pub fn colors(window: &Window, cx: &App) -> Colors {
        let theme = Self::get(cx);
        if theme.is_dark(window) {
            theme.dark
        } else {
            theme.light
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Rgba;

    fn luminance(color: Hsla) -> f32 {
        let Rgba { r, g, b, .. } = color.to_rgb();
        let linear = |c: f32| {
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    }

    fn contrast(a: Hsla, b: Hsla) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    fn surfaces(c: &Colors) -> [Hsla; 6] {
        [
            c.surface,
            c.surface_container_lowest,
            c.surface_container_low,
            c.surface_container,
            c.surface_container_high,
            c.surface_container_highest,
        ]
    }

    /// Text on its background: 4.5:1.
    fn text_pairs(c: &Colors) -> Vec<(Hsla, Hsla)> {
        let mut pairs = vec![
            (c.on_primary, c.primary),
            (c.on_primary_container, c.primary_container),
            (c.on_primary_fixed, c.primary_fixed),
            (c.on_primary_fixed_variant, c.primary_fixed_dim),
            (c.on_secondary, c.secondary),
            (c.on_secondary_container, c.secondary_container),
            (c.on_secondary_fixed, c.secondary_fixed),
            (c.on_secondary_fixed_variant, c.secondary_fixed_dim),
            (c.on_tertiary, c.tertiary),
            (c.on_tertiary_container, c.tertiary_container),
            (c.on_tertiary_fixed, c.tertiary_fixed),
            (c.on_tertiary_fixed_variant, c.tertiary_fixed_dim),
            (c.on_error, c.error),
            (c.on_error_container, c.error_container),
            (c.inverse_on_surface, c.inverse_surface),
            (c.inverse_primary, c.inverse_surface),
            // The icon in the handle of a switch that is on.
            (c.on_primary_container, c.on_primary),
            // The label of the selected destination of a navigation bar.
            (c.secondary, c.surface_container),
        ];
        for surface in surfaces(c) {
            pairs.extend([
                (c.on_surface, surface),
                (c.on_surface_variant, surface),
                (c.primary, surface),
                (c.error, surface),
            ]);
        }
        pairs
    }

    #[test]
    fn default_shapes_are_material() {
        let shapes = Shapes::default();
        let radii = [shapes.field, shapes.menu, shapes.snackbar, shapes.chip];
        assert_eq!(radii, [4.0, 4.0, 4.0, 8.0]);
        let large = [shapes.card, shapes.dialog, shapes.sheet];
        assert_eq!(large, [12.0, 28.0, 28.0]);
        let full = [shapes.button, shapes.icon_button, shapes.search_bar];
        assert_eq!(full, [Shapes::FULL; 3]);
    }

    #[gpui::test]
    fn a_negative_or_nan_radius_is_square(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            let mut theme = Theme::default();
            theme.shapes.button = -4.0;
            theme.shapes.card = f32::NAN;
            theme.shapes.chip = 0.0;
            cx.set_global(theme);
            let shapes = Theme::shapes(cx);
            assert_eq!([shapes.button, shapes.card, shapes.chip], [0.0; 3]);
            assert_eq!(shapes.dialog, 28.0);
        });
    }

    #[test]
    fn baseline_text_reaches_4_5_to_1() {
        for colors in [Colors::light(), Colors::dark()] {
            for (i, (text, back)) in text_pairs(&colors).into_iter().enumerate() {
                let ratio = contrast(text, back);
                assert!(ratio >= 4.5, "text pair {i}: {ratio}");
            }
        }
    }

    #[test]
    fn baseline_field_outlines_and_icons_reach_3_to_1() {
        let roles = Roles::default();
        for colors in [Colors::light(), Colors::dark()] {
            for surface in surfaces(&colors) {
                for role in [roles.field_outline, roles.field_line, roles.icon] {
                    assert!(contrast(role(&colors), surface) >= 3.0);
                }
            }
        }
    }

    #[test]
    fn baseline_outlines_and_focus_ring_reach_3_to_1() {
        for colors in [Colors::light(), Colors::dark()] {
            // The surfaces a control sits on, or is filled with.
            for surface in surfaces(&colors) {
                assert!(contrast(colors.outline, surface) >= 3.0);
                // The outline and the fill of a destructive button.
                assert!(contrast(colors.error, surface) >= 3.0);
                assert!(contrast(colors.primary, surface) >= 3.0);
                // The dot of an avatar that is away, on what `Avatar::fill` names.
                assert!(contrast(colors.tertiary, surface) >= 3.0);
                // The bar of a progress indicator on its track.
                assert!(contrast(colors.primary, colors.secondary_container) >= 3.0);
                // The icon in the handle of a switch that is off.
                assert!(contrast(colors.surface_container_highest, colors.outline) >= 3.0);
                // The focus outline of the search bar.
                assert!(contrast(colors.secondary, surface) >= 3.0);
            }
        }
    }

    #[test]
    fn themes_are_equal_when_they_draw_the_same() {
        let theme = Theme::default();
        let with = |icon: fn(&Colors) -> Hsla| Theme {
            roles: Roles {
                icon,
                ..Roles::default()
            },
            ..theme
        };
        // Another function than the default one, for the same colour.
        assert_eq!(
            with(|colors| std::convert::identity(colors.on_surface_variant)),
            theme
        );
        assert_ne!(with(|colors| colors.primary), theme);

        let bordered = Theme {
            borders: Borders {
                menu: Some(|colors| colors.outline),
                ..Borders::default()
            },
            ..theme
        };
        assert_ne!(bordered, theme);
    }
}
