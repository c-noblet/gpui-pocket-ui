//! A small table: a header, rows of text, columns that can be sorted.
//!
//! ```rust,ignore
//! DataTable::new("trips", "Trips")
//!     .column(Column::new("City", 120.0).sortable())
//!     .column(Column::new("Nights", 80.0).numeric().sortable())
//!     .row(["Lyon", "2"])
//!     .sorted(0, SortOrder::Ascending, "sorted ascending")
//!     .on_sort(cx.listener(|this, &column, _, cx| this.sort_by(column, cx)));
//! ```
//!
//! The app orders the rows: `on_sort` only says which header was pressed. The table is made
//! for a few dozen rows, all of them built. When its columns are wider than the screen it
//! scrolls sideways; a finger that moves up or down scrolls the page.
//!
//! **Keyboard and screen reader.** The table takes the focus, where the left and right
//! arrows scroll it, as do the scroll actions of a screen reader.
//!
//! Material 3 has no specification for data tables and androidx.compose.material3 has no
//! table: rows of at least 48 dp, 16 dp beside a cell and the body medium text are choices of
//! this crate.

#![expect(clippy::arithmetic_side_effects, reason = "lengths and indices")]

use std::rc::Rc;

use gpui::accesskit::{Action, Role};
use gpui::{
    App, Div, ElementId, FontWeight, KeyDownEvent, ScrollHandle, SharedString, Stateful, Window,
    div, point, prelude::*, px, rems, transparent_black,
};

use super::pan;
use crate::icon::{self, glyph};
use crate::pressable::{OnClick, TARGET, pressable, state_layer};
use crate::theme::{Colors, Theme};

/// Padding beside what a cell shows.
const PADDING: f32 = 16.0;
/// Padding above and below what a cell shows.
const PADDING_Y: f32 = 8.0;
/// Room between a header and its arrow.
const GAP: f32 = 4.0;
/// Side of the arrow of a sorted column.
const ARROW: f32 = 18.0;
/// Text size and line, in rems so that they follow the text size.
const TEXT: (f32, f32) = (0.875, 1.25);
/// Pixels of one rem at 100 % text: a column grows with the text.
const REM: f32 = 16.0;
/// The part of the width an arrow key scrolls.
const PAGE: f32 = 0.5;

/// Which way a column is sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    /// Smallest first.
    Ascending,
    /// Largest first.
    Descending,
}

/// One column of a [`DataTable`].
pub struct Column {
    label: SharedString,
    width: f32,
    numeric: bool,
    sortable: bool,
}

impl Column {
    /// `label` is in the header; `width` is in dp at 100 % text and grows with the text.
    pub fn new(label: impl Into<SharedString>, width: f32) -> Self {
        Self {
            label: label.into(),
            width,
            numeric: false,
            sortable: false,
        }
    }

    /// Numbers: aligned to the right.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }

    /// Its header can be pressed.
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }
}

type OnSort = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

struct Sorted {
    column: usize,
    order: SortOrder,
    spoken: SharedString,
}

/// A table of text.
#[derive(IntoElement)]
pub struct DataTable {
    id: ElementId,
    label: SharedString,
    columns: Vec<Column>,
    rows: Vec<Vec<SharedString>>,
    sorted: Option<Sorted>,
    on_sort: Option<OnSort>,
}

impl DataTable {
    /// `label` names the table to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            sorted: None,
            on_sort: None,
        }
    }

    /// Add a column, before the rows.
    pub fn column(mut self, column: Column) -> Self {
        self.columns.push(column);
        self
    }

    /// Add a row, a cell for each column.
    pub fn row<S: Into<SharedString>>(mut self, cells: impl IntoIterator<Item = S>) -> Self {
        self.rows.push(cells.into_iter().map(Into::into).collect());
        self
    }

    /// The column the rows are sorted by. `spoken` says which way, in the app's language.
    pub fn sorted(
        mut self,
        column: usize,
        order: SortOrder,
        spoken: impl Into<SharedString>,
    ) -> Self {
        self.sorted = Some(Sorted {
            column,
            order,
            spoken: spoken.into(),
        });
        self
    }

    /// Runs with the index of the pressed header.
    pub fn on_sort(mut self, on_sort: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_sort = Some(Rc::new(on_sort));
        self
    }
}

fn cell(column: &Column) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(GAP))
        .w(rems(column.width / REM))
        .min_w(px(TARGET))
        .min_h(px(TARGET))
        .px(px(PADDING))
        .py(px(PADDING_Y))
        .text_size(rems(TEXT.0))
        .line_height(rems(TEXT.1))
        .when(column.numeric, Styled::justify_end)
}

fn text(value: SharedString) -> Div {
    div().min_w_0().child(value)
}

fn header_cell(
    index: usize,
    column: &Column,
    sorted: Option<&Sorted>,
    on_sort: Option<&OnSort>,
    colors: &Colors,
) -> Stateful<Div> {
    let sorted = sorted.filter(|sorted| sorted.column == index);
    let arrow = sorted.map(|sorted| {
        let path = match sorted.order {
            SortOrder::Ascending => icon::ARROW_UPWARD,
            SortOrder::Descending => icon::ARROW_DOWNWARD,
        };
        glyph(path.into(), colors.on_surface_variant, Some(ARROW))
    });
    let drawn = cell(column)
        .relative()
        .font_weight(FontWeight::MEDIUM)
        .text_color(colors.on_surface)
        .child(text(column.label.clone()))
        .children(arrow);
    let spoken: SharedString = match sorted {
        Some(sorted) => format!("{}, {}", column.label, sorted.spoken).into(),
        None => column.label.clone(),
    };
    let id = ("data-table-header", index);
    let Some(on_sort) = on_sort.filter(|_| column.sortable).cloned() else {
        return div()
            .id(id)
            .role(Role::ColumnHeader)
            .aria_label(spoken)
            .aria_column_index(index + 1)
            .flex()
            .flex_none()
            .p(px(GAP))
            .child(drawn);
    };
    let pressed: OnClick = Rc::new(move |_, window, cx| on_sort(&index, window, cx));
    // The target keeps room around what it draws: the cell gives it up.
    let drawn = drawn.child(state_layer(colors.on_surface).rounded_none());
    pressable(
        id,
        Role::ColumnHeader,
        spoken,
        false,
        colors.primary,
        Some(pressed),
    )
    .debug_selector(move || format!("header-{index}"))
    .aria_column_index(index + 1)
    .flex_none()
    .rounded_none()
    .child(drawn)
}

fn header(table: &DataTable, colors: &Colors) -> Stateful<Div> {
    let cells = table.columns.iter().enumerate().map(|(index, column)| {
        header_cell(
            index,
            column,
            table.sorted.as_ref(),
            table.on_sort.as_ref(),
            colors,
        )
    });
    div()
        .id("data-table-head")
        .role(Role::Row)
        .aria_row_index(1)
        .flex()
        .border_b_1()
        .border_color(colors.outline_variant)
        .children(cells)
}

fn body_row(
    index: usize,
    cells: Vec<SharedString>,
    columns: &[Column],
    colors: &Colors,
) -> Stateful<Div> {
    let cells = cells
        .into_iter()
        .zip(columns)
        .enumerate()
        .map(|(at, (value, column))| {
            // The same room around as a header that is pressed.
            div()
                .id(("data-table-cell", index * columns.len() + at))
                .role(Role::Cell)
                .aria_label(value.clone())
                .aria_column_index(at + 1)
                .flex()
                .flex_none()
                .p(px(GAP))
                .child(
                    cell(column)
                        .debug_selector(move || format!("cell-{index}-{at}"))
                        .child(text(value)),
                )
        });
    div()
        .id(("data-table-row", index))
        .role(Role::Row)
        .aria_row_index(index + 2)
        .flex()
        .border_b_1()
        .border_color(colors.outline_variant)
        .text_color(colors.on_surface_variant)
        .children(cells)
}

/// Scroll sideways by a part of the width: -1 to the start, 1 to the end.
fn scroll(handle: &ScrollHandle, towards: f32, window: &mut Window) {
    let step = handle.bounds().size.width * (PAGE * towards);
    let offset = handle.offset();
    let x = (offset.x - step).max(-handle.max_offset().x).min(px(0.0));
    handle.set_offset(point(x, offset.y));
    window.refresh();
}

fn keys(element: Stateful<Div>, handle: &ScrollHandle) -> Stateful<Div> {
    let (key, left, right) = (handle.clone(), handle.clone(), handle.clone());
    element
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let towards = match event.keystroke.key.as_str() {
                "left" => -1.0,
                "right" => 1.0,
                _ => return,
            };
            cx.stop_propagation();
            scroll(&key, towards, window);
        })
        .on_a11y_action(Action::ScrollLeft, move |_, window, _| {
            scroll(&left, -1.0, window);
        })
        .on_a11y_action(Action::ScrollRight, move |_, window, _| {
            scroll(&right, 1.0, window);
        })
}

impl RenderOnce for DataTable {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let handle = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let head = header(&self, &colors);
        let rows = std::mem::take(&mut self.rows);
        let rows: Vec<_> = rows
            .into_iter()
            .enumerate()
            .map(|(index, cells)| body_row(index, cells, &self.columns, &colors))
            .collect();

        let ring = colors.primary;
        let selector = self.id.clone();
        let scrolled = div()
            .id((self.id.clone(), "sideways"))
            .flex()
            .w_full()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&handle)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .child(head)
                    .children(rows),
            );
        let table = div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Table)
            .aria_label(self.label)
            .aria_column_count(self.columns.len())
            .tab_index(0)
            .border(px(2.0))
            .border_color(transparent_black())
            .focus_visible(move |style| style.border_color(ring))
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .min_w_0()
            .child(scrolled);
        pan::hold(keys(table, &handle))
    }
}

#[cfg(test)]
mod tests;
