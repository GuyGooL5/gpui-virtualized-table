use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, div, px,
};

pub struct Virtualizer<T> {
    scroll_handle: ScrollHandle,
    estimate_size: f32, // TODO: turn into a fn
    items: Vec<T>,
    buffer: usize,
}

impl<T> Virtualizer<T> {
    pub fn new(
        items: Vec<T>,
        scroll_handle: ScrollHandle,
        estimate_size: f32,
        buffer: usize,
    ) -> Self {
        Self {
            scroll_handle,
            estimate_size,
            items,
            buffer,
        }
    }

    fn scroll_container_size(&self) -> f32 {
        self.estimate_size * (self.items.len() as f32)
    }

    fn container_size(&self) -> f32 {
        self.scroll_handle.bounds().size.height.to_f64() as f32
    }

    fn offset(&self) -> f32 {
        -self.scroll_handle.offset().y.to_f64() as f32
    }

    fn skip(&self) -> usize {
        ((self.offset() / self.estimate_size) - self.buffer as f32).clamp(0.0, f32::MAX) as usize
    }

    fn limit(&self) -> usize {
        ((self.container_size() / self.estimate_size) + self.buffer as f32 * 2.0) as usize
    }

    pub fn render_virtualized_box<F>(&self, render_item: F) -> impl IntoElement
    where
        F: Fn(usize, &T) -> AnyElement,
    {
        let children = self
            .items
            .iter()
            .enumerate()
            .skip(self.skip())
            .take(self.limit())
            .map(|(index, item)| {
                div()
                    .absolute()
                    .w_full()
                    .h(px(self.estimate_size))
                    .top(px(((index) as f32) * self.estimate_size))
                    .child(render_item(index, item))
            });

        div()
            .id("virtualized-table")
            .w_full()
            .h_full()
            .track_scroll(&self.scroll_handle)
            .overflow_y_scroll()
            .child(
                div()
                    .absolute()
                    .w_full()
                    .h(px(self.scroll_container_size()))
                    .children(children),
            )
    }
}
