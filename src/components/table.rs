use gpui::{
    AnyElement, Context, Div, FontWeight, IntoElement, Length, ParentElement, Render, ScrollHandle,
    Styled, Window, div,
};

use crate::components::virtualizer::Virtualizer;

pub struct TableColDef<TRowModel> {
    pub header: String,
    pub render_header: fn(header: &String) -> AnyElement,
    pub render_cell: fn(&TRowModel) -> AnyElement,
    pub width: Length,
}

pub struct Table<TRowModel>
where
    TRowModel: 'static,
{
    columns: Vec<TableColDef<TRowModel>>,
    virtualizer: Virtualizer<TRowModel>,
}

impl<TRowModel> Table<TRowModel> {
    pub fn new(
        rows: Vec<TRowModel>,
        columns: Vec<TableColDef<TRowModel>>,
        estimate_size: f32,
    ) -> Self {
        Self {
            virtualizer: Virtualizer::new(rows, ScrollHandle::new(), estimate_size, 10),
            columns,
        }
    }

    fn render_header_row(&self, children: Vec<impl IntoElement>) -> Div {
        div()
            .flex()
            .rounded_lg()
            .px_3()
            .py_2()
            .gap_2()
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(gpui::rgb(0xa1a1aa))
            .bg(gpui::rgb(0x27272a))
            .children(children)
    }

    fn render_row(&self, row: &TRowModel) -> impl IntoElement {
        div()
            .relative()
            .flex()
            .w_full()
            .px_3()
            .py_2()
            .gap_2()
            .text_color(gpui::white())
            .font_weight(FontWeight::SEMIBOLD)
            .children(
                self.columns
                    .iter()
                    .map(|column| div().w(column.width).child((column.render_cell)(row)))
                    .collect::<Vec<_>>(),
            )
    }
}

impl<TRowModel> Render for Table<TRowModel> {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let header_row = self.render_header_row(
            self.columns
                .iter()
                .map(|c| div().w(c.width).child((c.render_header)(&c.header)))
                .collect::<Vec<_>>(),
        );

        let virtual_rows = self
            .virtualizer
            .render_virtualized_box(|_index, item| self.render_row(item).into_any_element());

        div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .p_4()
            .bg(gpui::rgb(0x18181b))
            .child(header_row)
            .child(virtual_rows)
    }
}
