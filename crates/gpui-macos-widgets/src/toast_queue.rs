//! State management for stacked [`Toast`](crate::Toast) notifications.

use gpui::SharedString;

use crate::ToastVariant;

/// A single queued toast notification entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastMessage {
    /// Unique monotonically increasing identifier within its [`ToastQueue`].
    pub id: u64,
    /// Semantic severity variant.
    pub variant: ToastVariant,
    /// Primary title text.
    pub title: SharedString,
    /// Optional secondary description text.
    pub message: Option<SharedString>,
}

/// Bounded FIFO queue backing stacked toast notifications.
#[derive(Debug, Clone)]
pub struct ToastQueue {
    items: Vec<ToastMessage>,
    max_visible: usize,
    next_id: u64,
}

impl Default for ToastQueue {
    fn default() -> Self {
        Self::new(3)
    }
}

impl ToastQueue {
    /// Creates a new queue that keeps at most `max_visible` toasts (minimum `1`).
    pub fn new(max_visible: usize) -> Self {
        Self {
            items: Vec::new(),
            max_visible: max_visible.max(1),
            next_id: 1,
        }
    }

    /// Returns the maximum number of visible toasts kept in the queue.
    pub fn max_visible(&self) -> usize {
        self.max_visible
    }

    /// Returns the currently queued toasts in insertion order (oldest first).
    pub fn items(&self) -> &[ToastMessage] {
        &self.items
    }

    /// Returns the number of queued toasts.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if there are no queued toasts.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Appends a new toast, evicting the oldest if the queue exceeds `max_visible`.
    ///
    /// Returns the assigned unique toast ID.
    pub fn push(
        &mut self,
        variant: ToastVariant,
        title: impl Into<SharedString>,
        message: Option<SharedString>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);

        if self.items.len() >= self.max_visible {
            let overflow = self.items.len() + 1 - self.max_visible;
            self.items.drain(0..overflow);
        }

        self.items.push(ToastMessage {
            id,
            variant,
            title: title.into(),
            message,
        });
        id
    }

    /// Dismisses the toast with the given `id`. Returns `true` if it was present.
    pub fn dismiss(&mut self, id: u64) -> bool {
        if let Some(pos) = self.items.iter().position(|t| t.id == id) {
            self.items.remove(pos);
            true
        } else {
            false
        }
    }

    /// Removes all queued toasts.
    pub fn clear(&mut self) {
        self.items.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_push_orders_and_assigns_monotonic_ids() {
        let mut q = ToastQueue::new(3);
        assert!(q.is_empty());
        assert_eq!(q.len(), 0);

        let a = q.push(ToastVariant::Info, "Saved", None);
        let b = q.push(
            ToastVariant::Success,
            "Uploaded",
            Some("3 files complete".into()),
        );
        assert!(b > a);
        assert_eq!(q.len(), 2);
        assert_eq!(q.items()[0].title.as_ref(), "Saved");
        assert_eq!(q.items()[1].message.as_deref(), Some("3 files complete"));
    }

    #[test]
    fn queue_evicts_oldest_when_full() {
        let mut q = ToastQueue::new(2);
        let a = q.push(ToastVariant::Info, "First", None);
        let b = q.push(ToastVariant::Warning, "Second", None);
        let c = q.push(ToastVariant::Error, "Third", None);

        assert_eq!(q.len(), 2);
        assert!(!q.dismiss(a));
        assert_eq!(q.items()[0].id, b);
        assert_eq!(q.items()[1].id, c);
    }

    #[test]
    fn queue_clamps_zero_capacity_to_one() {
        let mut q = ToastQueue::new(0);
        assert_eq!(q.max_visible(), 1);
        q.push(ToastVariant::Info, "One", None);
        q.push(ToastVariant::Info, "Two", None);
        assert_eq!(q.len(), 1);
        assert_eq!(q.items()[0].title.as_ref(), "Two");
    }

    #[test]
    fn queue_dismiss_and_clear() {
        let mut q = ToastQueue::new(3);
        let a = q.push(ToastVariant::Info, "A", None);
        let b = q.push(ToastVariant::Info, "B", None);
        assert!(q.dismiss(a));
        assert!(!q.dismiss(a));
        assert_eq!(q.len(), 1);
        assert_eq!(q.items()[0].id, b);

        q.clear();
        assert!(q.is_empty());
    }
}
