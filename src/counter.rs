use crate::app;
use crate::ui::AppWindow;

#[derive(Debug, Copy, Clone)]
pub enum Message {
    Increment,
    Decrement,
    Reset,
}

impl From<Message> for app::Message {
    fn from(msg: Message) -> Self {
        Self::Counter(msg)
    }
}

#[derive(Debug, Default)]
pub struct Counter {
    count: i32,
}

impl Counter {
    pub fn bind(window: &AppWindow) {
        window.on_decrement(|| app::App::send(Message::Decrement));
        window.on_reset(|| app::App::send(Message::Reset));
        window.on_increment(|| app::App::send(Message::Increment));
    }

    /// Updates the state depending on the message, and returns a boolean telling App if it should
    /// update the UI.
    pub const fn update(&mut self, msg: Message) -> bool {
        match msg {
            Message::Increment => self.count += 1,
            Message::Decrement => self.count -= 1,
            Message::Reset => self.count = 0,
        }

        true
    }

    pub fn view(&self, window: &AppWindow) {
        window.set_count(self.count);
    }
}

#[cfg(test)]
mod tests {
    use super::{Counter, Message};

    #[test]
    fn increment_increments_the_count() {
        let mut counter = Counter::default();

        assert!(counter.update(Message::Increment));
        assert_eq!(counter.count, 1);

        assert!(counter.update(Message::Increment));
        assert_eq!(counter.count, 2);
    }

    #[test]
    fn decrement_decrements_the_count() {
        let mut counter = Counter::default();

        assert!(counter.update(Message::Decrement));
        assert_eq!(counter.count, -1);
    }

    #[test]
    fn reset_clears_the_count() {
        let mut counter = Counter::default();
        counter.update(Message::Increment);
        counter.update(Message::Increment);

        assert!(counter.update(Message::Reset));
        assert_eq!(counter.count, 0);
    }
}
