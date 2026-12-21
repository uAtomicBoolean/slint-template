use crate::counter;
use crate::ui::AppWindow;
use anyhow::Context;
use slint::ComponentHandle;
use std::cell::RefCell;

#[derive(Debug)]
pub enum Message {
    Counter(counter::Message),
}

thread_local! {
    // The running app is None while `run()` hasn't been called.
    // Once initialized, it lives in the UI thread.
    static APP: RefCell<Option<App >> = const { RefCell::new(None) };
}

pub struct App {
    window: AppWindow,

    counter: counter::Counter,
}

/// Entry point: wires each feature to its component, shows the components, then runs the event
/// loop until the app quits.
pub fn run(window: AppWindow) -> anyhow::Result<()> {
    let app = App {
        window,
        counter: counter::Counter::default(),
    };

    app.bind();
    app.view();
    app.window.show()?;

    APP.set(Some(app));

    let result = slint::run_event_loop();

    drop(APP.take());

    result.context("Error while running or entering the event loop.")
}

impl App {
    /// Lets each feature turn the callbacks of its component into messages.
    fn bind(&self) {
        counter::Counter::bind(&self.window);
    }

    /// Sends a message to the app. Can be called from any thread.
    ///
    /// The message is handled on the UI thread, at the next turn of the event loop. It is never
    /// handled during the call, so `send` can be called from anywhere, `App::update` included.
    ///
    /// The template does not throttle anything: pacing belongs to the thread that produces the
    /// messages, with whatever timeout or rate limit it needs.
    pub fn send(msg: impl Into<Message>) {
        let msg = msg.into();

        let result = slint::invoke_from_event_loop(move || {
            APP.with_borrow_mut(|app| {
                if let Some(app) = app {
                    app.update(msg);
                } else {
                    tracing::warn!(?msg, "Message dropped as the app is not initialized.");
                }
            });
        });

        if let Err(err) = result {
            tracing::warn!("Message dropped, the event loop is not running.");
            tracing::warn!("{err}");
        }
    }

    /// Hands a message to its feature, then refreshes the view of that feature only if necessary.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Messages might carry own data."
    )]
    fn update(&mut self, msg: Message) {
        match msg {
            Message::Counter(msg) => {
                if self.counter.update(msg) {
                    self.counter.view(&self.window);
                }
            }
        }
    }

    /// Shows the initial state of every feature. Called once, before the event loop starts.
    fn view(&self) {
        self.counter.view(&self.window);
    }
}

#[cfg(test)]
mod tests {
    use super::Message;

    /// Messages cross threads, so they must stay `Send`: no `Rc`, `ModelRc` or component handle.
    #[test]
    fn messages_can_be_sent_from_another_thread() {
        fn assert_send<T: Send>() {}

        assert_send::<Message>();
    }
}
