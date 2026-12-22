//! Layout & Data Display showcase page.

use gpui::{Context, div, px};
use gpui_macos::prelude::*;

use crate::state::GalleryApp;

pub fn render(app: &GalleryApp, cx: &mut Context<GalleryApp>) -> impl IntoElement {
    let e = cx.entity().downgrade();
    let secondary = cx.theme().colors.secondary_label;
    let sort_dir = if app.table_sort_asc {
        SortDirection::Ascending
    } else {
        SortDirection::Descending
    };

    vstack()
        .gap(px(18.0))
        .child(
            Breadcrumb::new("bc-demo")
                .item(BreadcrumbItem::new("Macintosh HD").icon(SfSymbol::ExternalDrive))
                .item(BreadcrumbItem::new("workspace").icon(SfSymbol::FolderFill))
                .item(BreadcrumbItem::new("gpui_macos").icon(SfSymbol::FolderFill))
                .item(BreadcrumbItem::new("src")),
        )
        .child(
            DisclosureGroup::new("disc-demo", "Advanced Build Options", app.disclosure_open)
                .on_toggle({
                    let e = e.clone();
                    move |v: &bool, _, cx| {
                        let v = *v;
                        let _ = e.update(cx, |this, cx| {
                            this.disclosure_open = v;
                            cx.notify();
                        });
                    }
                })
                .content(
                    div()
                        .text_size(px(12.5))
                        .text_color(secondary)
                        .child("Runtime Metal shaders and font-kit system rendering are enabled."),
                ),
        )
        .child(
            SplitView::horizontal()
                .first_size(px(230.0))
                .first(
                    TreeView::new()
                        .node(
                            TreeNode::new("tn-root", "gpui_macos", 0)
                                .icon(SfSymbol::FolderFill)
                                .expandable(app.tree_expanded)
                                .on_toggle({
                                    let e = e.clone();
                                    move |_, cx| {
                                        let _ = e.update(cx, |this, cx| {
                                            this.tree_expanded = !this.tree_expanded;
                                            cx.notify();
                                        });
                                    }
                                }),
                        )
                        .node(if app.tree_expanded {
                            TreeNode::new("tn-c", "crates", 1).icon(SfSymbol::FolderFill)
                        } else {
                            TreeNode::new("tn-c", "Cargo.toml", 0).icon(SfSymbol::DocText)
                        })
                        .node(
                            TreeNode::new(
                                "tn-lib",
                                "lib.rs",
                                if app.tree_expanded { 2 } else { 0 },
                            )
                            .icon(SfSymbol::CurlyBraces)
                            .selected(true),
                        ),
                )
                .second(
                    div().pl(px(12.0)).child(
                        TableView::new("tbl-demo")
                            .column(TableColumn::new("Component").sort(Some(sort_dir)))
                            .column(TableColumn::new("Category"))
                            .column(TableColumn::new("Status"))
                            .row(["TabView", "Navigation", "Ready"])
                            .row(["DatePicker", "Pickers", "Ready"])
                            .row(["FilePicker", "Pickers", "Native NSOpenPanel"])
                            .row(["AlertDialog", "Overlays", "Ready"])
                            .selected_row(app.selected_table_row)
                            .on_sort({
                                let e = e.clone();
                                move |_, _, cx| {
                                    let _ = e.update(cx, |this, cx| {
                                        this.table_sort_asc = !this.table_sort_asc;
                                        cx.notify();
                                    });
                                }
                            })
                            .on_select({
                                let e = e.clone();
                                move |idx: &usize, _, cx| {
                                    let idx = *idx;
                                    let _ = e.update(cx, |this, cx| {
                                        this.selected_table_row = Some(idx);
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                ),
        )
        .child(
            hstack()
                .gap(px(16.0))
                .items_start()
                .child(
                    div().flex_1().child(
                        List::new()
                            .item(
                                ListItem::new("li-0", "README.md")
                                    .subtitle("Updated 2m ago")
                                    .icon(SfSymbol::DocText)
                                    .trailing("4 KB")
                                    .selected(app.selected_list_idx == 0)
                                    .on_click({
                                        let e = e.clone();
                                        move |_, cx| {
                                            let _ = e.update(cx, |this, cx| {
                                                this.selected_list_idx = 0;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .item(
                                ListItem::new("li-1", "Cargo.toml")
                                    .subtitle("Workspace manifest")
                                    .icon(SfSymbol::Gear)
                                    .trailing("2 KB")
                                    .selected(app.selected_list_idx == 1)
                                    .on_click(move |_, cx| {
                                        let _ = e.update(cx, |this, cx| {
                                            this.selected_list_idx = 1;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    ),
                )
                .child(
                    InspectorPanel::new("Inspector")
                        .child(KeyValueRow::new("Engine", "GPUI 0.3.0"))
                        .child(KeyValueRow::new("Compiler", "rustc 1.100.0"))
                        .child(KeyValueRow::new("Icons", "SF Symbols (Native)")),
                ),
        )
        .child(
            Card::new().child(
                EmptyState::new(SfSymbol::Tray, "No Pending Tasks")
                    .description("You're all caught up.")
                    .action(Button::primary("New Item").icon(SfSymbol::Plus)),
            ),
        )
}
