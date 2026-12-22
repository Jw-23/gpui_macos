//! Ergonomic callback binding helpers reducing `cx.listener(...)` boilerplate.

use gpui::{App, Context, Window};

/// Extension trait adding concise event-binding methods to GPUI's [`Context`].
pub trait CallbackExt<V: 'static> {
    /// Binds a click/action handler that takes `(&mut self, &mut Window, &mut Context<Self>)`.
    fn bind_click(
        &self,
        f: fn(&mut V, &mut Window, &mut Context<V>),
    ) -> impl Fn(&mut Window, &mut App) + 'static;

    /// Binds a value-change handler that takes `(&mut self, &T, &mut Window, &mut Context<Self>)`.
    fn bind<T: 'static>(
        &self,
        f: fn(&mut V, &T, &mut Window, &mut Context<V>),
    ) -> impl Fn(&T, &mut Window, &mut App) + 'static;
}

impl<V: 'static> CallbackExt<V> for Context<'_, V> {
    fn bind_click(
        &self,
        f: fn(&mut V, &mut Window, &mut Context<V>),
    ) -> impl Fn(&mut Window, &mut App) + 'static {
        let entity = self.entity().downgrade();
        move |window, cx| {
            let _ = entity.update(cx, |this, cx| f(this, window, cx));
        }
    }

    fn bind<T: 'static>(
        &self,
        f: fn(&mut V, &T, &mut Window, &mut Context<V>),
    ) -> impl Fn(&T, &mut Window, &mut App) + 'static {
        let entity = self.entity().downgrade();
        move |value, window, cx| {
            let _ = entity.update(cx, |this, cx| f(this, value, window, cx));
        }
    }
}
