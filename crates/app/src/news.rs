use crate::menu::Order;
use crate::platform;
use std::sync::mpsc::{Receiver, Sender, channel};

#[derive(Clone, Debug)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct Question {
    pub text: String,
    pub hint: String,
    pub yes: &'static str,
    pub no: &'static str,
}

pub struct News {
    send: Sender<Order>,
    heard: Receiver<Order>,
}

impl News {
    pub fn new() -> News {
        let (send, heard) = channel();
        News { send, heard }
    }

    pub fn orders(&self) -> impl Iterator<Item = Order> + '_ {
        self.heard.try_iter()
    }

    pub fn ask_to_start_with_computer(&self) {
        let question = Question {
            text: "Shall I start with your computer? You can change this in the tray menu.".into(),
            hint: "Desktop Freeloaders can start with your computer. Turn it on in the tray menu.".into(),
            yes: "Yes please",
            no: "No thanks",
        };
        let send = self.send.clone();
        std::thread::spawn(move || {
            if let Some(yes) = platform::ask(&question) {
                let _ = send.send(Order::StartWithComputer(yes));
            }
        });
    }
}
