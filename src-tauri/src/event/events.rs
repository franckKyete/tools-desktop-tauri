// #[derive(Clone)]
// pub enum Event {
//     NewConnection(String),
//     MessageUpdate(String),
//     Disconnected(String),
//     Reconnected(String),
//     Clipboard(String),
// }
//
// #[derive(Eq, Hash, PartialEq)]
// pub enum EventName {
//     NewConnection,
//     MessageUpdate,
//     Disconnected,
//     Clipboard,
// }
//
// impl Event {
//     pub fn name(&self) -> EventName {
//         match self {
//             Event::NewConnection(_) => EventName::NewConnection,
//             Event::MessageUpdate(_) => EventName::MessageUpdate,
//             Event::Disconnected(_) => EventName::Disconnected,
//             Event::Reconnected(_) => EventName::Disconnected,
//             Event::Clipboard(_) => EventName::Clipboard,
//         }
//     }
// }

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct DisconnectedEvent {
    pub id: String,
}
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct ConnectedEvent {
    pub id: String,
}
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct ClipboardEvent {
    pub text: String,
}
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct ReconnectedEvent {
    pub id: String,
}
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct MessageUpdateEvent {
    pub id: String,
}
