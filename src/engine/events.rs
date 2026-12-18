#[derive(Debug)]
pub enum SmgnEvent {
    Quit,
}

pub trait SmgnEventProvider {
    fn get_event(&mut self) -> Option<SmgnEvent>;
}
