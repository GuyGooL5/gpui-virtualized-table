mod components;

use crate::components::table::{Table, TableColDef};
use gpui::{
    App, AppContext, Application, Bounds, IntoElement, Length, ParentElement, WindowBounds,
    WindowOptions, div, px, size,
};

pub struct ExampleRowModel {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
}

fn main() {
    let columns = vec![
        TableColDef {
            header: "ID".to_string(),
            render_header: |header| div().child(header.clone()).into_any_element(),
            render_cell: |row: &ExampleRowModel| div().child(row.id.clone()).into_any_element(),
            width: Length::Auto,
        },
        TableColDef {
            header: "FULL NAME".to_string(),
            render_header: |header| div().child(header.clone()).into_any_element(),
            render_cell: |row| {
                div()
                    .child(format!("{} {}", row.first_name, row.last_name))
                    .into_any_element()
            },
            width: Length::Auto,
        },
    ];

    let rows = (1..1_000_000)
        .map(|idx| ExampleRowModel {
            id: idx.to_string(),
            first_name: "John".into(),
            last_name: "Doe".into(),
        })
        .collect::<Vec<_>>();

    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.), px(500.0)), cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Table::new(rows, columns, 40.0)),
        )
        .unwrap();
    });
}
