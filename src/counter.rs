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
        app::Message::Counter(msg)
    }
}

#[derive(Debug, Default)]
pub struct Counter {
    count: i32,
}

impl Counter {
    pub fn bind(&self, window: &AppWindow) {
        window.on_decrement(|| app::App::send(Message::Decrement));
        window.on_reset(|| app::App::send(Message::Reset));
        window.on_increment(|| app::App::send(Message::Increment));
    }

    /// Updates the state depending on the message, and returns a boolean telling App if it should
    /// update the UI.
    pub fn update(&mut self, msg: Message) -> bool {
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
