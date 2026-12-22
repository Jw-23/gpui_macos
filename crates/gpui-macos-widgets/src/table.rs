//! Sortable macOS [`TableView`] with alternating rows and selection.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type IndexHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// Column sort direction indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    /// Ascending order (`chevron.up`).
    Ascending,
    /// Descending order (`chevron.down`).
    Descending,
}

/// Column header definition for [`TableView`].
pub struct TableColumn {
    title: SharedString,
    sort: Option<SortDirection>,
}

impl TableColumn {
    /// Creates a new column header.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            sort: None,
        }
    }

    /// Shows a sort direction chevron on this header.
    pub fn sort(mut self, direction: Option<SortDirection>) -> Self {
        self.sort = direction;
        self
    }
}

/// Clean macOS data table with sortable header strip and row selection.
#[derive(IntoElement)]
pub struct TableView {
    id: ElementId,
    columns: Vec<TableColumn>,
    rows: Vec<Vec<SharedString>>,
    selected_row: Option<usize>,
    on_sort: Option<IndexHandler>,
    on_select: Option<IndexHandler>,
}

impl TableView {
    /// Creates a new table view.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            selected_row: None,
            on_sort: None,
            on_select: None,
        }
    }

    /// Appends a column header.
    pub fn column(mut self, col: TableColumn) -> Self {
        self.columns.push(col);
        self
    }

    /// Appends a row of cell strings.
    pub fn row<I, S>(mut self, cells: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.rows.push(cells.into_iter().map(Into::into).collect());
        self
    }

    /// Marks the currently selected row index.
    pub fn selected_row(mut self, index: Option<usize>) -> Self {
        self.selected_row = index;
        self
    }

    /// Called with the column index when a header is clicked.
    pub fn on_sort(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_sort = Some(Rc::new(handler));
        self
    }

    /// Called with the row index when a row is clicked.
    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TableView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let base_id = self.id;

        let mut header = div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(28.0))
            .bg(colors.toolbar_bg)
            .border_b_1()
            .border_color(colors.separator);

        for (cidx, col) in self.columns.into_iter().enumerate() {
            let cid = ElementId::Name(format!("{:?}-col-{}", base_id, cidx).into());
            let mut hcell = div()
                .id(cid)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .flex_1()
                .min_w_0()
                .h_full()
                .px(px(12.0))
                .text_size(px(11.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.secondary_label)
                .cursor_pointer()
                .hover(move |s| s.text_color(colors.label))
                .child(col.title);

            if let Some(dir) = col.sort {
                hcell = hcell.child(
                    Icon::new(match dir {
                        SortDirection::Ascending => SfSymbol::ChevronUp,
                        SortDirection::Descending => SfSymbol::ChevronDown,
                    })
                    .point_size(px(9.0))
                    .weight(SymbolWeight::Bold)
                    .color(colors.accent),
                );
            }

            if let Some(on_sort) = self.on_sort.clone() {
                hcell = hcell.on_click(move |_: &ClickEvent, window, cx| on_sort(&cidx, window, cx));
            }

            header = header.child(hcell);
        }

        let mut body = div().flex().flex_col().w_full();
        for (ridx, cells) in self.rows.into_iter().enumerate() {
            let is_sel = self.selected_row == Some(ridx);
            let bg = if is_sel {
                colors.accent_soft
            } else if ridx % 2 == 1 {
                colors.row_alt_bg
            } else {
                gpui::transparent_black()
            };

            let rid = ElementId::Name(format!("{:?}-row-{}", base_id, ridx).into());
            let mut row = div()
                .id(rid)
                .flex()
                .flex_row()
                .items_center()
                .h(px(28.0))
                .bg(bg)
                .cursor_pointer();

            for cell in cells {
                row = row.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .px(px(12.0))
                        .text_size(px(12.5))
                        .text_color(if is_sel { colors.accent } else { colors.label })
                        .child(cell),
                );
            }

            if let Some(on_select) = self.on_select.clone() {
                row = row.on_click(move |_: &ClickEvent, window, cx| on_select(&ridx, window, cx));
            }

            body = body.child(row);
        }

        div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(theme.radii.card)
            .bg(colors.group_bg)
            .border_1()
            .border_color(colors.hairline)
            .overflow_hidden()
            .child(header)
            .child(body)
    }
}
